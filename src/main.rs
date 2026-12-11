mod api;
mod config;
mod db;
mod error;
mod state;

use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use axum::Router;
use tower_http::limit::RequestBodyLimitLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cfg = config::Config::from_env();
    let addr = cfg.bind_addr();
    let upload_dir = cfg.upload_dir.clone();
    let max_bytes = cfg.max_upload_bytes;
    tokio::fs::create_dir_all(&upload_dir).await?;

    let state = state::AppState::new(cfg);
    state.clone().spawn_cleanup();

    let upload_limit = max_bytes.saturating_add(1024 * 1024); // headroom for multipart framing

    let app = Router::new()
        .route("/health", get(api::health))
        .route("/api/upload", post(api::upload))
        .route("/api/sample", post(api::sample))
        .route("/api/db/{id}/schema", get(api::get_schema).delete(api::delete_session))
        .route("/api/db/{id}/tables/{table}", get(api::get_table))
        .route("/api/db/{id}/tables/{table}/rows", get(api::get_rows))
        // Axum's Multipart/Bytes extractors default to a 2 MB body limit that is
        // independent of tower-http's RequestBodyLimitLayer. Raise it explicitly.
        .layer(DefaultBodyLimit::max(upload_limit))
        .layer(RequestBodyLimitLayer::new(upload_limit))
        .fallback(get(api::serve_root))
        .route("/{*path}", get(api::serve_frontend))
        .with_state(state);

    tracing::info!("SQLite Viewer listening on http://{addr} (uploads in {})", upload_dir.display());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
