use axum::{routing::get, Router};

use super::AppState;

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health Check",
    responses(
        (status = 200, description = "Server is alive")
    )
)]
pub async fn health_check() -> &'static str {
    "alive"
}

pub fn health_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_check))
}