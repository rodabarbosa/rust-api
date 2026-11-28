use axum::{routing::get, Router};

/// Returns the server welcome message.
///
/// # Returns
///
/// The text `API Running.` when the application is responding.
#[utoipa::path(
    get,
    path = "/",
    tag = "Health",
    summary = "Check server status",
    description = "Public endpoint that returns 'API Running.' when the server is up. No authentication required.",
    operation_id = "root",
    responses(
        (status = 200, description = "Server is running; returns 'API Running.'.")
    )
)]
pub async fn root() -> &'static str {
    "API Running."
}

/// Registers the root route on the application router.
pub fn root_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new().route("/", get(root))
}
