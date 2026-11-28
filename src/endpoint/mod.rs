pub mod auth;
pub mod health;
pub mod root;
pub mod weather;

pub use auth::auth_routes;
pub use health::health_routes;
pub use root::root_routes;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
pub use weather::{weather_routes, AppState};

/// Shared state injected into every application route.
#[derive(Clone)]
pub struct CombinedState {
    /// State responsible for weather forecasts.
    pub weather_state: AppState,
}

impl CombinedState {
    /// Creates the application state with all substates initialized.
    pub fn new() -> Self {
        Self {
            weather_state: AppState::new(),
        }
    }
}

/// Standard response envelope used by every JSON endpoint.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct Response<T> {
    /// Data returned on success; `null` when an error occurred.
    pub data: Option<T>,
    /// Error message on failure; `null` on success.
    pub error: Option<String>,
}
