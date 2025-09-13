use serde::{Deserialize, Serialize};
use std::env;

/// Application configuration structure
/// 
/// Contains all configurable parameters for the Easy Server application.
/// Configuration can be loaded from environment variables or .env file,
/// with sensible defaults provided for all fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server port number (default: 3000)
    pub port: u16,
    /// Server host address (default: "0.0.0.0" - listen on all interfaces)
    pub host: String,
    /// Logging level (default: "info")
    /// Valid values: trace, debug, info, warn, error
    pub log_level: String,
    /// Optional database connection URL for future database features
    pub database_url: Option<String>,
}

impl Default for Config {
    /// Create default configuration with sensible defaults
    fn default() -> Self {
        Self {
            port: 3000,
            host: "0.0.0.0".to_string(),
            log_level: "info".to_string(),
            database_url: None,
        }
    }
}

impl Config {
    /// Load configuration from environment variables and .env file
    /// 
    /// This method loads configuration in the following order:
    /// 1. Default values
    /// 2. Values from .env file (if it exists)
    /// 3. Values from environment variables (highest priority)
    /// 
    /// # Environment Variables
    /// 
    /// - `PORT`: Server port number (e.g., "8080")
    /// - `HOST`: Server host address (e.g., "127.0.0.1")
    /// - `LOG_LEVEL`: Logging level (e.g., "debug")
    /// - `DATABASE_URL`: Database connection string (optional)
    /// 
    /// # Returns
    /// 
    /// * `Ok(Config)` - Successfully loaded configuration
    /// * `Err(anyhow::Error)` - Configuration loading error
    /// 
    /// # Example
    /// 
    /// ```bash
    /// # Set environment variables
    /// export PORT=8080
    /// export LOG_LEVEL=debug
    /// cargo run
    /// ```
    /// 
    /// Or create a `.env` file:
    /// ```env
    /// PORT=8080
    /// HOST=127.0.0.1
    /// LOG_LEVEL=debug
    /// ```
    pub fn load() -> anyhow::Result<Self> {
        // Load .env file if it exists (ignores errors if file doesn't exist)
        dotenvy::dotenv().ok();

        // Start with default configuration
        let mut config = Config::default();

        // Override with environment variables (environment variables take precedence)
        if let Ok(port) = env::var("PORT") {
            config.port = port.parse()?;
        }

        if let Ok(host) = env::var("HOST") {
            config.host = host;
        }

        if let Ok(log_level) = env::var("LOG_LEVEL") {
            config.log_level = log_level;
        }

        if let Ok(database_url) = env::var("DATABASE_URL") {
            config.database_url = Some(database_url);
        }

        Ok(config)
    }
}
