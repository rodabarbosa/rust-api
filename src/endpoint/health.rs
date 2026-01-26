use axum::{routing::get, Router};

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

pub fn health_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new()
        .route("/health", get(health_check))
}