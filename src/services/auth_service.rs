use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use uuid::Uuid;

use crate::{
    db::DbPool,
    error::{AppError, AppResult},
    models::user_model::{Account, Claims, LoginRequest, RegisterRequest, User, UserResponse},
    services::password::{hash_password, verify_password},
};

pub async fn register_user(pool: &DbPool, payload: RegisterRequest) -> AppResult<UserResponse> {
    let email = payload.email.clone();
    let name = payload.name.clone();
    let password = payload.password;
    let role = payload.role.unwrap_or_else(|| "user".to_string());
    let mut tx = pool.begin().await.map_err(AppError::SqlxError)?;
    // 1. check if email already exists
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT id, email, name, role, is_active, created_at, updated_at FROM users WHERE email = $1"
    )
    .bind(&payload.email).fetch_optional(&mut *tx)
    .await
    .map_err(AppError::SqlxError)?;

    if existing_user.is_some() {
        return Err(AppError::Conflict(
            "Email is already registered".to_string(),
        ));
    }

    let user_id = Uuid::now_v7();
    let account_id = Uuid::now_v7();
    let now = Utc::now();

    let password_hash = hash_password(&password)?;

    sqlx::query(
        r#"
        INSERT INTO users (id, email, name, role, is_active,created_at, updated_at)
        VALUES ($1,$2,$3,$4,TRUE,$5,$6)
        "#,
    )
    .bind(user_id)
    .bind(&email)
    .bind(&name)
    .bind(&role)
    .bind(now)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::SqlxError)?;

    sqlx::query(
        r#"
        INSERT INTO accounts (id, user_id, provider_id, password_hash, created_at, updated_at)
            VALUES ($1, $2, 'email', $3, $4, $5)
        "#,
    )
    .bind(account_id)
    .bind(user_id)
    .bind(&password_hash)
    .bind(now)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::SqlxError)?;

    tx.commit().await.map_err(AppError::SqlxError)?;

    Ok(UserResponse {
        id: user_id,
        email,
        name,
        role,
    })
}

pub async fn login_user(
    pool: &DbPool,
    payload: LoginRequest,
    jwt_secret: &str,
) -> AppResult<String> {
    // 1. fetch user by email
    let user= sqlx::query_as::<_, User>(
        "SELECT id, email, name, role, is_active, created_at, updated_at FROM users WHERE email = $1"
        )
        .bind(&payload.email)
        .fetch_optional(pool)
        .await
        .map_err(AppError::SqlxError)?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;
    if !user.is_active {
        return Err(AppError::Forbidden("User account is disabled".to_string()));
    }
    println!("user id: {}", user.id);
    // 2. fetch associate account credential
    let query = "SELECT id, user_id, provider_id, password_hash, created_at, updated_at FROM accounts WHERE user_id = $1 AND provider_id = 'email'";

    let account = sqlx::query_as::<_, Account>(query)
        .bind(user.id)
        .fetch_optional(pool)
        .await
        .map_err(AppError::SqlxError)?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

    println!("this code run after fetch account");
    // 3. Verify password
    let is_valid = verify_password(&payload.password, &account.password_hash)?;
    if !is_valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }

    // 4. Generate JWT token (expires in 24 hours)
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(24))
        .expect("Valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: user.id,
        email: user.email,
        role: user.role,
        exp: expiration,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::InternalServerError(format!("failed to generate token : {}", e)))?;

    Ok(token)
}

pub fn verify_jwt(token: &str, jwt_secret: &str) -> AppResult<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))?;

    Ok(token_data.claims)
}
