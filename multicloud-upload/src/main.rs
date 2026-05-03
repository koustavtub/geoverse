mod api;
mod auth;
mod config;
mod models;
mod queue;
mod reconciliation;
mod services;
mod telemetry;
mod worker;

use axum::{routing::get, Router};
use config::UploadConfig;
use services::CircuitBreakerRegistry;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::info;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub config: Arc<UploadConfig>,
    pub circuit_breakers: Arc<CircuitBreakerRegistry>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = UploadConfig::load()?;
    let _telem = telemetry::init_telemetry("upload-service", &cfg.otlp_endpoint)?;
    info!(service = "upload-service", "Starting up");

    let pool = PgPoolOptions::new()
        .max_connections(cfg.db_max_connections)
        .connect(&cfg.database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("../migrations").run(&pool).await?;

    let cbs = Arc::new(CircuitBreakerRegistry::new(
        cfg.cb_failure_threshold,
        cfg.cb_reset_timeout_secs,
    ));

    let state = AppState {
        db: pool,
        config: Arc::new(cfg.clone()),
        circuit_breakers: cbs,
    };

    // ── Kafka consumer worker ────────────────────────────────────────────────
    let worker_state = state.clone();
    tokio::spawn(async move {
        worker::run_consumer(worker_state).await;
    });

    // ── Reconciliation loop ──────────────────────────────────────────────────
    let recon_state = state.clone();
    tokio::spawn(async move {
        reconciliation::run_loop(recon_state).await;
    });

    // ── HTTP API ─────────────────────────────────────────────────────────────
    let app = Router::new()
        .route("/health", get(api::health))
        // auth
        .route("/auth/login", axum::routing::post(api::login))
        // upload
        .route("/upload/v1/request", axum::routing::post(api::request_upload))
        .route("/upload/v1/status/:upload_id", get(api::upload_status))
        .route("/upload/v1/uploads", get(api::list_uploads))
        // admin
        .route("/admin/tenants", axum::routing::post(api::create_tenant))
        .route(
            "/admin/provider-configs",
            axum::routing::post(api::create_provider_config),
        )
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .with_state(state);

    let addr = format!("0.0.0.0:{}", cfg.port);
    info!(addr = %addr, "Upload service listening");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}