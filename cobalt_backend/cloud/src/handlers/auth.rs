use axum::{extract::State, http::StatusCode, Extension, Json};
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde_json::json;

use crate::email::ContactForm;
use crate::models::{
    Claims, ForgotPasswordRequest, LoginRequest, LoginResponse, ResetPasswordRequest, User,
};
use crate::utils::security::{
    generate_reset_token, hash_password, hash_token, validate_password, validate_username,
    verify_password,
};
use crate::{AppState, Contact, ResponseMsg};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let username = payload.username.trim();
    let password = payload.password.trim();

    if username.is_empty() || password.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username and password required".into()));
    }

    let user: Option<User> = sqlx::query_as(
        "SELECT id, username, password_hash, created_at FROM users WHERE username = ? COLLATE NOCASE",
    )
    .bind(username)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("DB error: {}", e)))?;

    let user = match user {
        Some(u) => u,
        None => return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into())),
    };

    match verify_password(password, &user.password_hash) {
        Ok(true) => {}
        Ok(false) => return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into())),
        Err(e) => {
            eprintln!("Password hash verification error for {}: {}", user.username, e);
            return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into()));
        }
    }

    let storage =
        crate::services::storage::StorageService::new(state.config.storage_base_path.clone());
    let user_dir = storage
        .ensure_user_dir(&user.username)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Storage dir error: {}", e)))?;

    let claims = Claims::new(user.username.clone());
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(LoginResponse {
        token,
        username: user.username,
        storage_path: user_dir.to_string_lossy().to_string(),
    }))
}

pub async fn me(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let storage =
        crate::services::storage::StorageService::new(state.config.storage_base_path.clone());
    let user_dir = storage
        .ensure_user_dir(&claims.sub)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Storage dir error: {}", e)))?;

    Ok(Json(json!({
        "username": claims.sub,
        "storage_path": user_dir.to_string_lossy().to_string()
    })))
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let username = validate_username(&payload.username)
        .map_err(|msg| (StatusCode::BAD_REQUEST, msg))?;
    let password = payload.password.trim();
    validate_password(password).map_err(|msg| (StatusCode::BAD_REQUEST, msg))?;

    let existing: Option<(i64,)> =
        sqlx::query_as("SELECT 1 FROM users WHERE username = ? COLLATE NOCASE LIMIT 1")
            .bind(&username)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| {
                eprintln!("DB error checking existing user: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
            })?;

    if existing.is_some() {
        return Err((StatusCode::CONFLICT, "Username already exists".into()));
    }

    let password_hash =
        hash_password(password).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    sqlx::query("INSERT INTO users (username, password_hash, created_at) VALUES (?, ?, ?)")
        .bind(&username)
        .bind(&password_hash)
        .bind(Utc::now().to_rfc3339())
        .execute(&state.db)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("UNIQUE constraint failed") {
                (StatusCode::CONFLICT, "Username already exists".into())
            } else {
                eprintln!("DB error inserting user: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
            }
        })?;

    // Pre-create storage directory PathBuf for user
    let storage =
        crate::services::storage::StorageService::new(state.config.storage_base_path.clone());
    let user_dir = storage
        .ensure_user_dir(&username)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Storage dir error: {}", e)))?;

    Ok(Json(json!({
        "status": "User registered successfully",
        "username": username,
        "storage_path": user_dir.to_string_lossy().to_string()
    })))
}

pub async fn create_contact(
    State(state): State<AppState>,
    Json(payload): Json<Contact>,
) -> Result<Json<ResponseMsg>, (StatusCode, String)> {
    let contact_form = ContactForm {
        name: payload.name.trim().to_string(),
        email: payload.email.trim().to_string(),
        message: payload.message.trim().to_string(),
    };

    if contact_form.name.is_empty()
        || contact_form.email.is_empty()
        || contact_form.message.is_empty()
    {
        return Err((StatusCode::BAD_REQUEST, "All fields required".into()));
    }

    sqlx::query("INSERT INTO contacts (name, email, message) VALUES (?, ?, ?)")
        .bind(&contact_form.name)
        .bind(&contact_form.email)
        .bind(&contact_form.message)
        .execute(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("DB error: {}", e)))?;

    if let Err(e) = crate::email::send_email_handler(Json(contact_form)).await {
        eprintln!("Email sending failed: {:?}", e);
    }

    Ok(Json(ResponseMsg {
        status: "Message received successfully".into(),
    }))
}

pub async fn forgot_password(
    State(state): State<AppState>,
    Json(payload): Json<ForgotPasswordRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let username = payload.username.trim();
    if username.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username is required".into()));
    }

    // Only create a reset token if the account exists, but always return the
    // same generic response to prevent username enumeration.
    let existing: Option<(String,)> =
        sqlx::query_as("SELECT username FROM users WHERE username = ? COLLATE NOCASE LIMIT 1")
            .bind(username)
            .fetch_optional(&state.db)
            .await
            .map_err(|e| {
                eprintln!("DB error during forgot_password: {}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
            })?;

    if let Some((canonical_username,)) = existing {
        let token = generate_reset_token();
        let token_h = hash_token(&token);
        let now = Utc::now();
        let expires = now + Duration::hours(1);

        let _ = sqlx::query(
            "INSERT INTO password_resets (username, token_hash, expires_at, used, created_at) VALUES (?, ?, ?, 0, ?)",
        )
        .bind(&canonical_username)
        .bind(&token_h)
        .bind(expires.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(&state.db)
        .await;

        println!(
            "Password reset token issued for user '{}' (expires {})",
            canonical_username,
            expires.to_rfc3339()
        );
    }

    Ok(Json(json!({
        "status": "success",
        "message": "If that username exists, a reset link has been sent to the registered email."
    })))
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<ResetPasswordRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let token = payload.token.trim();
    let new_password = payload.new_password.trim();

    if token.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Reset token is required".into()));
    }
    validate_password(new_password).map_err(|msg| (StatusCode::BAD_REQUEST, msg))?;

    let token_h = hash_token(token);
    let row: Option<(i64, String, String, i64)> = sqlx::query_as(
        "SELECT id, username, expires_at, used FROM password_resets WHERE token_hash = ? LIMIT 1",
    )
    .bind(&token_h)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        eprintln!("DB error looking up reset token: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
    })?;

    let (reset_id, username, expires_at, used) = match row {
        Some(r) => r,
        None => return Err((StatusCode::BAD_REQUEST, "Invalid or expired reset token".into())),
    };

    if used != 0 {
        return Err((StatusCode::BAD_REQUEST, "Reset token has already been used".into()));
    }

    let expiry = DateTime::parse_from_rfc3339(&expires_at)
        .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid or expired reset token".into()))?;
    if Utc::now() > expiry.with_timezone(&Utc) {
        return Err((StatusCode::BAD_REQUEST, "Reset token has expired".into()));
    }

    let new_hash =
        hash_password(new_password).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    sqlx::query("UPDATE users SET password_hash = ? WHERE username = ?")
        .bind(&new_hash)
        .bind(&username)
        .execute(&state.db)
        .await
        .map_err(|e| {
            eprintln!("DB error updating password: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
        })?;

    sqlx::query("UPDATE password_resets SET used = 1 WHERE id = ?")
        .bind(reset_id)
        .execute(&state.db)
        .await
        .map_err(|e| {
            eprintln!("DB error marking reset token used: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
        })?;

    Ok(Json(json!({
        "status": "success",
        "message": "Password has been reset successfully."
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::config::Config;
    use std::sync::Arc;

    async fn test_state() -> AppState {
        let pool = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let dir = std::env::temp_dir().join(format!("cobalt_auth_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let config = Config {
            storage_base_path: dir.to_string_lossy().to_string(),
            db_path: "sqlite::memory:".to_string(),
            server_port: 8001,
            _default_user: "ibrahim3595".to_string(),
            jwt_secret: "test-secret-key-at-least-32-bytes-long!".to_string(),
            encryption_key: "test-only-32-byte-aes-gcm-key-00".to_string(),
        };
        AppState {
            db: pool,
            config: Arc::new(config),
        }
    }

    #[tokio::test]
    async fn register_login_and_duplicate_conflict() {
        let state = test_state().await;

        // Register succeeds
        let res = register(
            State(state.clone()),
            Json(LoginRequest {
                username: "Alice_01".into(),
                password: "password123".into(),
            }),
        )
        .await;
        assert!(res.is_ok());

        // Case-insensitive duplicate fails with 409
        let dup = register(
            State(state.clone()),
            Json(LoginRequest {
                username: "alice_01".into(),
                password: "password123".into(),
            }),
        )
        .await;
        assert_eq!(dup.unwrap_err().0, StatusCode::CONFLICT);

        // Login succeeds (case-insensitive)
        let ok = login(
            State(state.clone()),
            Json(LoginRequest {
                username: "alice_01".into(),
                password: "password123".into(),
            }),
        )
        .await;
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap().0.username, "Alice_01");

        // Bad password returns 401
        let bad = login(
            State(state.clone()),
            Json(LoginRequest {
                username: "Alice_01".into(),
                password: "wrongpassword".into(),
            }),
        )
        .await;
        assert_eq!(bad.unwrap_err().0, StatusCode::UNAUTHORIZED);

        // Seeded user with empty password hash returns 401 (not 500)
        let seeded = login(
            State(state.clone()),
            Json(LoginRequest {
                username: "ibrahim3595".into(),
                password: "anything".into(),
            }),
        )
        .await;
        assert_eq!(seeded.unwrap_err().0, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn forgot_and_reset_password_flow() {
        let state = test_state().await;

        let _ = register(
            State(state.clone()),
            Json(LoginRequest {
                username: "bob_user".into(),
                password: "oldpassword".into(),
            }),
        )
        .await
        .unwrap();

        // Issue reset token manually through table to verify reset_password consumes it once
        let token = generate_reset_token();
        let token_h = hash_token(&token);
        let now = Utc::now();
        let expires = now + Duration::hours(1);
        sqlx::query(
            "INSERT INTO password_resets (username, token_hash, expires_at, used, created_at) VALUES (?, ?, ?, 0, ?)",
        )
        .bind("bob_user")
        .bind(&token_h)
        .bind(expires.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(&state.db)
        .await
        .unwrap();

        // Reset succeeds
        let reset = reset_password(
            State(state.clone()),
            Json(ResetPasswordRequest {
                token: token.clone(),
                new_password: "newpassword9".into(),
            }),
        )
        .await;
        assert!(reset.is_ok());

        // Reuse fails with 400
        let reuse = reset_password(
            State(state.clone()),
            Json(ResetPasswordRequest {
                token,
                new_password: "anotherpassword".into(),
            }),
        )
        .await;
        assert_eq!(reuse.unwrap_err().0, StatusCode::BAD_REQUEST);

        // Old password fails, new password succeeds
        assert!(login(
            State(state.clone()),
            Json(LoginRequest {
                username: "bob_user".into(),
                password: "oldpassword".into(),
            }),
        )
        .await
        .is_err());

        assert!(login(
            State(state.clone()),
            Json(LoginRequest {
                username: "bob_user".into(),
                password: "newpassword9".into(),
            }),
        )
        .await
        .is_ok());
    }
}