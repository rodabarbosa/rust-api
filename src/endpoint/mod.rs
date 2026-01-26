pub mod auth;
pub mod health;
pub mod weather;

pub use auth::auth_routes;
pub use health::health_routes;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
pub use weather::{weather_routes, AppState};

#[derive(Clone)]
pub struct CombinedState {
    pub weather_state: AppState,
}

impl CombinedState {
    pub fn new() -> Self {
        Self {
            weather_state: AppState::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct Response<T> {
    pub data: Option<T>,
    pub error: Option<String>,
}