use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::error::AppError;

pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|err| AppError::BadRequest(format!("Invalid JSON payload :{}", err)))?;

        if let Err(validation_errors) = value.validate() {
            let mut errors_map = serde_json::Map::new();

            for (field, field_errors) in validation_errors.field_errors() {
                let messages: Vec<serde_json::Value> = field_errors
                    .iter()
                    .map(|err| {
                        let msg = err
                            .message
                            .as_ref()
                            .map(|m| m.to_string())
                            .unwrap_or_else(|| "Validation error".to_string());
                        serde_json::Value::String(msg)
                    })
                    .collect();
                errors_map.insert(field.to_string(), serde_json::Value::Array(messages));
            }

            let error_response = serde_json::json!({
                "success": false,
                "message" : "Validate failed",
                "errors": errors_map
            });

            return Err(AppError::ValidationError(error_response));
        }

        Ok(ValidatedJson(value))
    }
}
