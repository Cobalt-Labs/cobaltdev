use axum::{
    extract::DefaultBodyLimit,
    middleware,
    routing::{delete, get, post},
    Router,
};
use std::time::Duration;

use crate::email::send_email_handler;
use crate::handlers::{auth, files};
use crate::middleware::auth::auth_middleware;
use crate::middleware::rate_limit::{rate_limit_middleware, RateLimiter};
use crate::middleware::security::add_security_layers;
use crate::AppState;

pub fn create_router(state: AppState) -> Router {
    let auth_limiter = RateLimiter::new(30, Duration::from_secs(60));

    let auth_routes = Router::new()
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/forgot-password", post(auth::forgot_password))
        .route("/api/auth/reset-password", post(auth::reset_password))
        .route("/login", post(auth::login))
        .route("/signup", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/register", post(auth::register))
        .route("/auth/forgot-password", post(auth::forgot_password))
        .route("/auth/reset-password", post(auth::reset_password))
        .route("/forgot-password", post(auth::forgot_password))
        .route("/api/login", post(auth::login))
        .route("/api/signup", post(auth::register))
        .layer(middleware::from_fn_with_state(
            auth_limiter,
            rate_limit_middleware,
        ));

    let protected_routes = Router::new()
        .route("/auth/me", get(auth::me))
        .route("/upload", post(files::upload_file_handler))
        .route("/files", get(files::list_files_handler))
        .route("/files/{id}/download", get(files::download_file_handler))
        .route("/files/{id}", delete(files::delete_file_handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .layer(DefaultBodyLimit::max(1024 * 1024 * 1024));

    let app = Router::new()
        .route("/", get(|| async { "Cobalt Backend Running - Secure Mode" }))
        .route("/api/contact", post(auth::create_contact))
        .route("/api/send-email", post(send_email_handler))
        .merge(auth_routes)
        .nest("/api", protected_routes)
        .with_state(state);

    add_security_layers(app)
}