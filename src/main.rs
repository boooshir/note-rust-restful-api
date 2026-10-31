mod config;
mod db;
mod error;
mod extractor;
mod handlers;
mod middleware;
mod models;
mod routes;
mod services;

use std::net::SocketAddr;
use tracing_subscriber::{
    fmt::{format::FmtSpan, time::FormatTime},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::{config::Config, db::init_db, routes::create_route};

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub jwt_secret: String,
}

struct MicrosecondTimer;
impl FormatTime for MicrosecondTimer {
    fn format_time(&self, w: &mut tracing_subscriber::fmt::format::Writer<'_>) -> std::fmt::Result {
        let now = std::time::SystemTime::now();
        if let Ok(duration) = now.duration_since(std::time::SystemTime::UNIX_EPOCH) {
            // Extracts exact seconds and microsecond fragments (.######)
            let secs = duration.as_secs();
            let micros = duration.subsec_micros();
            return write!(w, "{}.{:06}", secs, micros);
        }
        write!(w, "unknown-time")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "my_api=debug,tower_http=debug".into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_timer(MicrosecondTimer)
                .with_span_events(FmtSpan::CLOSE),
        )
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

    // let app = Router::new()
    //     .route("/health", get(|| async { "Ok" }))
    //     .route("/api/auth/register", post(register_handler))
    //     .route("/api/auth/login", post(login_handler))
    //     .route("/api/users", get(get_users))
    //     .route("/api/notes", get(get_notes).post(create_note))
    //     .route(
    //         "/api/notes/{id}",
    //         patch(update_note).delete(soft_delete_note),
    //     )
    //     .layer(Extension(state.jwt_secret.clone()))
    //     .with_state(state)
    //     .layer(TraceLayer::new_for_http())
    //     .layer(CorsLayer::permissive());
    let app = create_route(state);

    let addr: SocketAddr = config.server_addr.parse()?;
    tracing::info!("Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("Server running on http://127.0.0.1:3000 with middleware enabled");
    axum::serve(listener, app).await?;
    Ok(())
}
