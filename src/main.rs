use zen_proxy::{config::Config, handlers, AppState};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Main entry point for the Easy Server application
/// 
/// This is a lightweight HTTP proxy server that forwards requests to target servers
/// specified in the `Container-Host` header. It provides health check endpoints
/// and comprehensive request/response logging.
/// 
/// # Features
/// 
/// - Health check endpoints (`/` and `/health`)
/// - HTTP proxy functionality (`/proxy/{*path}`)
/// - CORS support for cross-origin requests
/// - Request/response tracing and logging
/// - Environment-based configuration
/// 
/// # Configuration
/// 
/// The server can be configured using environment variables:
/// - `PORT`: Server port (default: 3000)
/// - `HOST`: Server host (default: 0.0.0.0)
/// - `LOG_LEVEL`: Log level (default: info)
/// 
/// # Example Usage
/// 
/// ```bash
/// # Start the server
/// cargo run
/// 
/// # Health check
/// curl http://localhost:3000/health
/// 
/// # Proxy a request
/// curl -X GET "http://localhost:3000/proxy/api/users" \
///   -H "Container-Host: https://api.example.com"
/// ```
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize structured logging with environment-based filtering
    // Default log level is debug for zen_proxy and tower_http
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zen_proxy=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration from environment variables and .env file
    let config = Config::load()?;
    tracing::info!("Configuration loaded: {:?}", config);

    // Create application state (currently minimal, but ready for future expansion)
    let app_state = AppState::new(config.clone());

    // Build the Axum router with all endpoints and middleware
    let app = axum::Router::new()
        // Health check endpoints for monitoring and load balancers
        .route("/", axum::routing::get(handlers::health_check))
        .route("/health", axum::routing::get(handlers::health_check))
        // Proxy route - catches all paths under /proxy and forwards to Container-Host
        .route("/proxy/{*path}", axum::routing::any(handlers::proxy_handler))
        .with_state(app_state)
        // Enable CORS for all origins (useful for development and cross-origin requests)
        .layer(CorsLayer::permissive())
        // Add request/response tracing for debugging and monitoring
        .layer(TraceLayer::new_for_http());

    // Create the server address from configuration
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Server starting on {}", addr);

    // Bind to the address and start serving requests
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
