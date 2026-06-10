mod models;
mod ingester;

use axum::{
    routing::{post, get},
    Router, Json, extract::State,
};
use std::sync::Arc;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use models::RawTelemetry;
use ingester::TelemetryIngester;

#[derive(Clone)]
struct AppState {
    ingester: Arc<TelemetryIngester>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting Nusantara-Atmosphere Data Muscle...");

    // Setup TimescaleDB Pool (using a dummy DB URL if not set)
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/weather_db".to_string());
    
    // We only connect if the URL is valid, otherwise we mock it to allow compilation checks
    let pool = PgPoolOptions::new()
        .max_connections(50)
        .connect(&db_url)
        .await;
        
    // If database isn't running yet locally, we just warn and panic if we want strict execution.
    // For boilerplate readiness, we unwrap but expect the DB to be running.
    let shared_pool = Arc::new(pool.unwrap_or_else(|_| panic!("Failed to connect to TimescaleDB. Please run migrations.")));
    let ingester = Arc::new(TelemetryIngester::new(shared_pool.clone()));

    let state = AppState { ingester };

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/ingest", post(ingest_data))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    tracing::info!("Listening on 0.0.0.0:8080");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn ingest_data(
    State(state): State<AppState>,
    Json(payload): Json<Vec<RawTelemetry>>,
) -> &'static str {
    for telemetry in payload {
        let _ = state.ingester.tx.send(telemetry).await;
    }
    "Ingested"
}
