use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};

use crate::{error::AppError, models::user_model::Claims, services::auth_service::verify_jwt};

#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing authorization header".to_string()))?;

        if !auth_header.starts_with("Bearer ") {
            return Err(AppError::Unauthorized(
                "Invalid authorization header format".to_string(),
            ));
        }

        let token = &auth_header[7..];

        // Retrieve jwt_secret injected by Extension(jwt_secret) layer
        let jwt_secret = parts.extensions.get::<String>().ok_or_else(|| {
            AppError::InternalServerError("JWT secret not configured in extensions".to_string())
        })?;

        let claims = verify_jwt(token, jwt_secret)?;
        Ok(AuthUser(claims))
    }
}

#[allow(dead_code)]
pub fn require_admin(claims: &Claims) -> Result<(), AppError> {
    if claims.role != "admin" {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }
    Ok(())
}
