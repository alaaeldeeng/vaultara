use std::net::SocketAddr;

use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use vaultara::api::create_router;
use vaultara::api::handlers::health::init_start_time;
use vaultara::infrastructure::config::Config;
use vaultara::infrastructure::database::Database;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // Initialize server start time for uptime tracking
    init_start_time();

    // Initialize logging
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,vaultara=debug,tower_http=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_target(true).with_thread_ids(true))
        .init();

    info!(
        "Starting Vaultara IAM Server v{}...",
        env!("CARGO_PKG_VERSION")
    );

    // Load configuration
    let config = Config::from_env()?;
    info!(
        "Configuration loaded: host={}, port={}",
        config.server.host, config.server.port
    );

    // Initialize database connection pool
    let database = Database::new(&config.database).await?;
    info!("Database connection pool established");

    // Run migrations
    database.run_migrations().await?;
    info!("Database migrations completed");

    // Create the application router
    let app = create_router(database.clone(), config.clone());

    // Bind to the configured address
    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port).parse()?;
    let listener = TcpListener::bind(addr).await?;

    info!("🚀 Vaultara server listening on http://{}", addr);
    info!("📚 API Documentation: http://{}/api/v1/docs", addr);
    info!("📊 Metrics: http://{}/metrics", addr);
    info!("💓 Health: http://{}/health", addr);
    info!(
        "🔑 OIDC Discovery: http://{}/.well-known/openid-configuration",
        addr
    );

    // Start the server
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
