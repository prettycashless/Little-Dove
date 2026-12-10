use std::{net::SocketAddr, sync::Arc, time::Instant};

use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    auth::{credentials::Credentials, rate_limit::LoginLimiter, session::SessionStore},
    config::Config,
    db::Db,
    state::AppState,
    templates::Templates,
};

mod auth;
mod backup;
mod config;
mod db;
mod middleware;
mod routes;
mod state;
mod status;
mod templates;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "little_dove=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let credentials = Credentials::new(&config.master_name, &config.password)?;
    let db = Db::open(&config.db_path)?;

    let state = Arc::new(AppState {
        sessions: SessionStore::new(config.session_ttl),
        limiter: LoginLimiter::new(),
        templates: Templates::new(),
        credentials,
        config: config.clone(),
        db,
        started: Instant::now(),
    });

    let addr: SocketAddr = config.bind.parse()?;
    let app = routes::router(state).layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Little-Dove listening on http://{addr}");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
