use crate::models::{Claims, FileMetadata};
use crate::services::storage::StorageService;
use crate::AppState;
use axum::{
    extract::{Multipart, Path, State},
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    Extension, Json,
};
use serde_json::json;
use uuid::Uuid;

pub async fn upload_file_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let storage = StorageService::with_key(
        state.config.storage_base_path.clone(),
        state.config.encryption_key_bytes(),
    );

    let mut uploaded_files = Vec::new();
    let mut errors = Vec::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let raw_name = match field.file_name() {
            Some(n) => n.to_string(),
            None => {
                errors.push("Missing file name".to_string());
                continue;
            }
        };

        let data = match field.bytes().await {
            Ok(d) => d,
            Err(e) => {
                errors.push(format!("Failed to read {}: {}", raw_name, e));
                continue;
            }
        };

        if data.is_empty() {
            errors.push(format!("{} is empty", raw_name));
            continue;
        }

        let (safe_name, storage_path, checksum, size_bytes) =
            match storage.upload_bytes(&claims.sub, &raw_name, data).await {
                Ok(res) => res,
                Err(e) => {
                    errors.push(format!("Failed to store {}: {}", raw_name, e));
                    continue;
                }
            };

        let file_id = Uuid::new_v4().to_string();

        if let Err(e) = sqlx::query(
            "INSERT INTO files (id, filename, storage_path, owner_username, size_bytes, checksum, uploaded_at) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&file_id)
        .bind(&safe_name)
        .bind(&storage_path)
        .bind(&claims.sub)
        .bind(size_bytes)
        .bind(&checksum)
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&state.db)
        .await {
            errors.push(format!("Database error for {}: {}", safe_name, e));
            continue;
        }

        println!(
            "Uploaded: {} ({} bytes) by {}",
            safe_name, size_bytes, claims.sub
        );
        uploaded_files.push(safe_name);
    }

    if !uploaded_files.is_empty() {
        let res = json!({
            "status": "success",
            "uploaded": uploaded_files,
            "errors": errors,
            "message": format!("Uploaded {} files", uploaded_files.len())
        });
        (StatusCode::OK, Json(res)).into_response()
    } else {
        let res = json!({
            "status": "error",
            "errors": errors,
            "message": "No files were uploaded successfully"
        });
        (StatusCode::BAD_REQUEST, Json(res)).into_response()
    }
}

pub async fn list_files_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> impl IntoResponse {
    let files = match sqlx::query_as::<_, FileMetadata>(
        "SELECT id, filename, storage_path, owner_username, size_bytes, checksum, uploaded_at FROM files WHERE owner_username = ? ORDER BY uploaded_at DESC"
    )
    .bind(&claims.sub)
    .fetch_all(&state.db)
    .await {
        Ok(f) => f,
        Err(e) => {
            eprintln!("List files error: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"}))
            ).into_response();
        }
    };

    (
        StatusCode::OK,
        Json(json!({
            "status": "success",
            "files": files,
            "count": files.len()
        })),
    )
        .into_response()
}

pub async fn download_file_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(file_id): Path<String>,
) -> impl IntoResponse {
    let meta: Option<FileMetadata> = match sqlx::query_as(
        "SELECT id, filename, storage_path, owner_username, size_bytes, checksum, uploaded_at FROM files WHERE id = ? AND owner_username = ?"
    )
    .bind(&file_id)
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await
    {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Download lookup error: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response();
        }
    };

    let meta = match meta {
        Some(m) => m,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({"error": "File not found"})),
            )
                .into_response();
        }
    };

    let storage = StorageService::with_key(
        state.config.storage_base_path.clone(),
        state.config.encryption_key_bytes(),
    );

    let bytes = match storage.get_bytes(&meta.storage_path).await {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Storage read error for {}: {}", meta.storage_path, e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Failed to read file"})),
            )
                .into_response();
        }
    };

    let disposition = format!(
        "attachment; filename=\"{}\"",
        meta.filename.replace('"', "")
    );
    let mut response = (StatusCode::OK, bytes).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(val) = HeaderValue::from_str(&disposition) {
        response
            .headers_mut()
            .insert(header::CONTENT_DISPOSITION, val);
    }
    response
}

pub async fn delete_file_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(file_id): Path<String>,
) -> impl IntoResponse {
    let meta: Option<FileMetadata> = match sqlx::query_as(
        "SELECT id, filename, storage_path, owner_username, size_bytes, checksum, uploaded_at FROM files WHERE id = ? AND owner_username = ?"
    )
    .bind(&file_id)
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await
    {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Delete lookup error: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Database error"})),
            )
                .into_response();
        }
    };

    let meta = match meta {
        Some(m) => m,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({"error": "File not found"})),
            )
                .into_response();
        }
    };

    let storage = StorageService::with_key(
        state.config.storage_base_path.clone(),
        state.config.encryption_key_bytes(),
    );
    if let Err(e) = storage.delete_file(&meta.storage_path).await {
        eprintln!("Storage delete warning for {}: {}", meta.storage_path, e);
    }

    if let Err(e) = sqlx::query("DELETE FROM files WHERE id = ? AND owner_username = ?")
        .bind(&file_id)
        .bind(&claims.sub)
        .execute(&state.db)
        .await
    {
        eprintln!("DB delete error for {}: {}", file_id, e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": "Database error"})),
        )
            .into_response();
    }

    (
        StatusCode::OK,
        Json(json!({
            "status": "success",
            "deleted": meta.id
        })),
    )
        .into_response()
}
