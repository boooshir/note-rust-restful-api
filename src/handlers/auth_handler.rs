use axum::{Json, extract::State};

use crate::{
    AppState,
    error::AppResult,
    models::user::{AuthResponse, LoginRequest, RegisterRequest},
    services::auth_service::{login_user, register_user},
};

pub async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<Json<crate::models::user::UserResponse>> {
    let user = register_user(&state.pool, payload).await?;
    Ok(Json(user))
}
pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let token = login_user(&state.pool, payload.clone(), &state.jwt_secret).await?;

    // Fetch user details or return token with basic user info
    // For simplicity, let's return the token and response wrapper
    // (We can expand user response payload as needed)
    let user = sqlx::query_as::<_, crate::models::user::User>(
        "SELECT id, email, name, role, is_active, created_at, updated_at FROM users WHERE email = $1"
    ).bind(&payload.email).fetch_one(&state.pool).await?;

    let response = AuthResponse {
        token,
        user: crate::models::user::UserResponse {
            id: user.id,
            email: user.email,
            name: user.name,
            role: user.role,
        },
    };

    Ok(Json(response))
}
