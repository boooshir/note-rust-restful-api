use axum::{Json, extract::State};

use crate::{
    AppState,
    error::AppResult,
    extractor::validated_json::ValidatedJson,
    models::{
        response_model::ApiResponse,
        user_model::{AuthResponse, LoginRequest, RegisterRequest},
    },
    services::auth_service::{login_user, register_user},
};

pub async fn register_handler(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<RegisterRequest>,
) -> AppResult<Json<ApiResponse<crate::models::user_model::UserResponse>>> {
    let user = register_user(&state.pool, payload).await?;
    Ok(Json(ApiResponse::success_with_message(
        user,
        "User registered successfulyy",
    )))
}
pub async fn login_handler(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<LoginRequest>,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    let token = login_user(&state.pool, payload.clone(), &state.jwt_secret).await?;

    // Fetch user details or return token with basic user info
    // For simplicity, let's return the token and response wrapper
    // (We can expand user response payload as needed)
    let user = sqlx::query_as::<_, crate::models::user_model::User>(
        "SELECT id, email, name, role, is_active, created_at, updated_at FROM users WHERE email = $1"
    ).bind(&payload.email).fetch_one(&state.pool).await?;

    let response = AuthResponse {
        token,
        user: crate::models::user_model::UserResponse {
            id: user.id,
            email: user.email,
            name: user.name,
            role: user.role,
        },
    };

    Ok(Json(ApiResponse::success(response)))
}
