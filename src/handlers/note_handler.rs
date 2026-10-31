use axum::{
    Json,
    extract::{Path, State},
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    AppState,
    error::{AppError, AppResult},
    extractor::validated_json::ValidatedJson,
    middleware::auth_middleware::AuthUser,
    models::{
        note_model::{CreateNoteRequest, Note, UpdateNoteRequest},
        response_model::ApiResponse,
    },
};

pub async fn get_notes(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> AppResult<Json<ApiResponse<Vec<Note>>>> {
    let notes = sqlx::query_as::<_, Note>(
        r#"
        SELECT id, user_id, title, content, created_at, updated_at, deleted_at
        FROM notes
        WHERE user_id = $1 AND deleted_at IS NULL
        ORDER BY created_at
        "#,
    )
    .bind(claims.sub)
    .fetch_all(&state.pool)
    .await
    .map_err(AppError::SqlxError)?;

    Ok(Json(ApiResponse::success(notes)))
}

pub async fn create_note(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    ValidatedJson(payload): ValidatedJson<CreateNoteRequest>,
) -> AppResult<Json<ApiResponse<Note>>> {
    let note_id = Uuid::now_v7();
    let now = Utc::now();

    let note = sqlx::query_as::<_, Note>(
        r#"
        INSERT INTO notes (id, user_id, title, content, created_at, updated_at)
        VALUES ($1,$2,$3,$4,$5,$6)
        RETURNING id, user_id, title, content, created_at, updated_at, deleted_at
        "#,
    )
    .bind(note_id)
    .bind(claims.sub)
    .bind(&payload.title)
    .bind(&payload.content)
    .bind(now)
    .bind(now)
    .fetch_one(&state.pool)
    .await
    .map_err(AppError::SqlxError)?;
    Ok(Json(ApiResponse::success(note)))
}

pub async fn update_note(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(note_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateNoteRequest>,
) -> AppResult<Json<ApiResponse<Note>>> {
    let now = Utc::now();

    let note = sqlx::query_as::<_, Note>(
        "SELECT id, user_id, title, content,created_at, updated_at, deleted_at, FROM notes WHERE id = $1 AND deleted_at IS NOT NULL"
    ).bind(note_id)
        .fetch_optional(&state.pool)
        .await
    .map_err(AppError::SqlxError)?
    .ok_or_else(|| AppError::NotFound("Note not found".to_string()))?;

    if note.user_id != claims.sub {
        return Err(AppError::Forbidden(
            "You do not have permission to update this note".to_string(),
        ));
    }

    let title = payload.title.unwrap_or(note.title);
    let content = payload.content.unwrap_or(note.content);

    let update_note = sqlx::query_as::<_, Note>(
        r#"
        UPDATE notes 
        SET title = $1, content = $2, updated_at = $3
        WHERE id $4
        RETURNING id, user_id, title, content, created_at, updated_at, deleted_at
        "#,
    )
    .bind(title)
    .bind(content)
    .bind(now)
    .bind(note_id)
    .fetch_one(&state.pool)
    .await
    .map_err(AppError::SqlxError)?;

    Ok(Json(ApiResponse::success(update_note)))
}

pub async fn soft_delete_note(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(note_id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    let now = Utc::now();

    let note = sqlx::query_as::<_, Note>(
        "SELECT id, user_id, title, content, created_at, updated_at, deleted_at FROM notes WHERE id = $1"
    )
        .bind(note_id)
        .fetch_optional(&state.pool)
        .await
    .map_err(AppError::SqlxError)?
    .ok_or_else(|| AppError::NotFound("Note not found".to_string()))?;

    if note.user_id != claims.sub {
        return Err(AppError::Forbidden(
            "You do not have permission to delete this note".to_string(),
        ));
    }

    sqlx::query("UPDATE notes SET deleted_at = $1, updated_at = $1 WHERE id = $2")
        .bind(now)
        .bind(note_id)
        .execute(&state.pool)
        .await
        .map_err(AppError::SqlxError)?;

    Ok(Json(ApiResponse::success(
        serde_json::json!({"message": "Not successfully deleted"}),
    )))
}
