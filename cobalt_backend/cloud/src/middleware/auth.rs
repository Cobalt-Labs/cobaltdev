use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use crate::models::models::Claims;
use crate::AppState;

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => header[7..].trim(),
        _ => {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Missing or invalid Authorization header".into(),
            ));
        }
    };

    if token.is_empty() {
        return Err((StatusCode::UNAUTHORIZED, "Missing bearer token".into()));
    }

    let mut validation = Validation::default();
    validation.validate_aud = false;

    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|e| {
        eprintln!("JWT decode error: {:?}", e);
        (StatusCode::UNAUTHORIZED, "Invalid token".into())
    })?;

    req.extensions_mut().insert(claims.claims);

    Ok(next.run(req).await)
}