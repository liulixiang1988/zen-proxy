pub mod config;
pub mod handlers;
pub mod models;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    pub config: config::Config,
    pub users: std::sync::Arc<tokio::sync::RwLock<HashMap<u32, models::User>>>,
}

impl AppState {
    pub fn new(config: config::Config) -> Self {
        Self {
            config,
            users: std::sync::Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }
}

/// Generic API response wrapper
#[derive(Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}
