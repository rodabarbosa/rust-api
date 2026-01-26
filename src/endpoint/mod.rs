pub mod health;
pub mod weather;

pub use health::health_routes;
pub use weather::{weather_routes, AppState};