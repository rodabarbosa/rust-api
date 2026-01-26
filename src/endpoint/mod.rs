pub mod auth;
pub mod health;
pub mod weather;

pub use auth::auth_routes;
pub use health::health_routes;
pub use weather::{weather_routes, AppState};

use crate::auth::AuthState;

#[derive(Clone)]
pub struct CombinedState {
    pub weather_state: AppState,
    pub auth_state: AuthState,
}

impl CombinedState {
    pub fn new() -> Self {
        Self {
            weather_state: AppState::new(),
            auth_state: AuthState::new(),
        }
    }
}