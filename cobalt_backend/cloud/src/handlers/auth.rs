use axum::{extract::State, http::StatusCode, Json};
use serde_json::json;
use jsonwebtoken::{encode, Header, EncodingKey};
use chrono::Utc;
use sqlx::SqlitePool;

use crate::models::{ForgotPasswordRequest, LoginRequest, LoginResponse, User, Claims};
use crate::utils::security::{hash_password, validate_password, validate_username, verify_password};
use crate::{ResponseMsg, Contact};
use crate::email::ContactForm;

pub async fn login(
    State(pool): State<SqlitePool>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let username = payload.username.trim();
    let password = payload.password.trim();

    if username.is_empty() || password.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username and password required".into()));
    }

    let user: Option<User> = sqlx::query_as(
        "SELECT id, username, password_hash, created_at FROM users WHERE username = ? COLLATE NOCASE"
    )
    .bind(username)
    .fetch_optional(&pool)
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

    let config = crate::config::config::Config::load()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let claims = Claims::new(user.username.clone());
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(LoginResponse { token, username: user.username }))
}

pub async fn register(
    State(pool): State<SqlitePool>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let username = validate_username(&payload.username)
        .map_err(|msg| (StatusCode::BAD_REQUEST, msg))?;
    let password = payload.password.trim();
    validate_password(password)
        .map_err(|msg| (StatusCode::BAD_REQUEST, msg))?;

    let existing: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM users WHERE username = ? COLLATE NOCASE LIMIT 1"
    )
    .bind(&username)
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        eprintln!("DB error checking existing user: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
    })?;

    if existing.is_some() {
        return Err((StatusCode::CONFLICT, "Username already exists".into()));
    }

    let password_hash = hash_password(password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    sqlx::query("INSERT INTO users (username, password_hash, created_at) VALUES (?, ?, ?)")
        .bind(&username)
        .bind(&password_hash)
        .bind(Utc::now().to_rfc3339())
        .execute(&pool)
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

    // Pre-create storage directory for user
    if let Ok(config) = crate::config::config::Config::load() {
        let storage = crate::services::storage::StorageService::new(config.storage_base_path);
        let user_dir = storage.get_user_dir(&username);
        let _ = std::fs::create_dir_all(&user_dir);
    }

    Ok(Json(json!({"status": "User registered successfully"})))
}

pub async fn create_contact(
    State(db): State<SqlitePool>,
    Json(payload): Json<Contact>,
) -> Result<Json<ResponseMsg>, (StatusCode, String)> {
    let contact_form = ContactForm {
        name: payload.name.trim().to_string(),
        email: payload.email.trim().to_string(),
        message: payload.message.trim().to_string(),
    };

    if contact_form.name.is_empty() || contact_form.email.is_empty() || contact_form.message.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "All fields required".into()));
    }

    sqlx::query("INSERT INTO contacts (name, email, message) VALUES (?, ?, ?)")
        .bind(&contact_form.name)
        .bind(&contact_form.email)
        .bind(&contact_form.message)
        .execute(&db)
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
    Json(payload): Json<ForgotPasswordRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let username = payload.username.trim();
    if username.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username is required".into()));
    }

    println!("Password reset requested for: {}", username);

    Ok(Json(json!({
        "status": "success",
        "message": "If that username exists, a reset link has been sent to the registered email."
    })))
}