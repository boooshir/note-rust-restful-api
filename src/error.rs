use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
#[allow(dead_code)]
pub enum AppError {
    SqlxError(sqlx::Error),
    InternalServerError(String),
    BadRequest(String),
    ValidationError(serde_json::Value),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => AppError::NotFound("Resource not found".to_string()),
            _ => AppError::SqlxError(err),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            AppError::SqlxError(ref e) => {
                tracing::error!("Database error : {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({"success": false, "error": "Internal database error".to_string()}),
                )
            }
            AppError::InternalServerError(msg) => {
                tracing::error!("Internal error: {}", msg);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({"success": false, "error": msg}),
                )
            }
            AppError::BadRequest(msg) => (
                StatusCode::BAD_REQUEST,
                json!({"success": false, "error": msg}),
            ),
            AppError::ValidationError(json_value) => (
                StatusCode::BAD_REQUEST,
                json_value, // <-- Returns the raw structured JSON directly without escaping!
            ),
            AppError::Unauthorized(msg) => (
                StatusCode::UNAUTHORIZED,
                json!({"success": false, "error": msg}),
            ),
            AppError::Forbidden(msg) => (
                StatusCode::FORBIDDEN,
                json!({"success": false, "error": msg}),
            ),
            AppError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                json!({"success": false, "error": msg}),
            ),
            AppError::Conflict(msg) => (
                StatusCode::CONFLICT,
                json!({"success": false, "error": msg}),
            ),
        };

        (status, Json(body)).into_response()
    }
}

pub type AppResult<T> = std::result::Result<T, AppError>;
