use axum::{routing::get, Router};

/// Checks whether the server is alive.
///
/// # Returns
///
/// The string `alive` when the application is responding.
#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    summary = "Check API health",
    description = "Public endpoint that checks whether the server is alive. No authentication required.",
    operation_id = "health_check",
    responses(
        (status = 200, description = "Server is alive; returns the text 'alive'.")
    )
)]
pub async fn health_check() -> &'static str {
    "alive"
}

/// Registers the health check route on the application router.
pub fn health_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new().route("/health", get(health_check))
}
