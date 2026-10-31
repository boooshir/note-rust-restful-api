use axum::{Json, extract::State};

use crate::{
    AppState,
    error::{AppError, AppResult},
    middleware::auth_middleware::{AuthUser, require_admin},
    models::user_model::User,
};

pub async fn get_users(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> AppResult<Json<Vec<User>>> {
    require_admin(&claims)
        .map_err(|_| AppError::Forbidden("you havenot access to this route".to_string()))?;
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT id, email, name,role, is_active, created_at, updated_at FROM users ORDER BY created_at DESC
        "#,
    )
    .fetch_all(&state.pool)
    .await
    .map_err(AppError::SqlxError)?;
    Ok(Json(users))
}
