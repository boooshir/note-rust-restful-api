use axum::{
    Extension, Router,
    routing::{get, patch, post},
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    AppState,
    handlers::{
        auth_handler::{login_handler, register_handler},
        note_handler::{create_note, get_notes, soft_delete_note, update_note},
        user_handler::get_users,
    },
};

fn auth_route() -> Router<AppState> {
    Router::new()
        .route("/register", post(register_handler))
        .route("/login", post(login_handler))
}

fn user_route() -> Router<AppState> {
    Router::new().route("/", get(get_users))
}

fn note_route() -> Router<AppState> {
    Router::new()
        .route("/", get(get_notes).post(create_note))
        .route("/{id}", patch(update_note).delete(soft_delete_note))
}

fn api_v1_routes() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth_route())
        .nest("/users", user_route())
        .nest("/notes", note_route())
}

pub fn create_route(state: AppState) -> Router {
    Router::new()
        .nest("/api/v1", api_v1_routes())
        .layer(Extension(state.jwt_secret.clone()))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}
