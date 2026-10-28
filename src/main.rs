mod config;
mod db;
mod error;
mod handlers;
mod middleware;
mod models;
mod services;

use axum::{
    Extension, Router,
    routing::{get, patch, post},
};
use std::net::SocketAddr;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::Config,
    db::init_db,
    handlers::{
        auth_handler::{login_handler, register_handler},
        note_handler::{create_note, get_notes, soft_delete_note, update_note},
    },
};

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub jwt_secret: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "my_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::init();
    let pool = init_db(&config.database_url)
        .await
        .expect("Failed to connect to database");
    tracing::info!("Successfully connected to PostgreSQL database!");

    let state = AppState {
        pool,
        jwt_secret: config.jwt_secret.clone(),
    };

    // let jwt_secret = config.jwt_secret.clone();

    let app = Router::new()
        .route("/health", get(|| async { "Ok" }))
        .route("/api/auth/register", post(register_handler))
        .route("/api/auth/login", post(login_handler))
        .route("/api/notes", get(get_notes).post(create_note))
        .route(
            "/api/notes/{id}",
            patch(update_note).delete(soft_delete_note),
        )
        .layer(Extension(state.jwt_secret.clone()))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    let addr: SocketAddr = config.server_addr.parse()?;
    tracing::info!("Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("Server running on http://127.0.0.1:3000 with middleware enabled");
    axum::serve(listener, app).await?;
    Ok(())
}
