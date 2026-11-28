use axum::{response::Html, routing::get, Router};
use serde_json::{json, Value};
use utoipa::OpenApi;
use utoipa_scalar::Scalar;

// Re-export for OpenAPI documentation
pub use crate::endpoint::auth::{LoginRequest, LoginResponse};
pub use crate::endpoint::weather::{CreateWeatherForecast, WeatherForecast};
pub use crate::endpoint::Response;

/// Generates the HTML page for the interactive Scalar documentation.
///
/// The OpenAPI document generated at compile time is extended at runtime with
/// the `bearer_auth` (JWT) security scheme.
async fn scalar_docs() -> Html<String> {
    let mut openapi: Value = serde_json::to_value(ApiDoc::openapi()).unwrap();

    // Add security scheme
    if let Some(components) = openapi.get_mut("components") {
        if let Some(components_obj) = components.as_object_mut() {
            let security_schemes = json!({
                "bearer_auth": {
                    "type": "http",
                    "scheme": "bearer",
                    "bearerFormat": "JWT",
                    "description": "JWT obtained from POST /auth/login. Send it in the Authorization header as Bearer <token>."
                }
            });
            components_obj.insert("securitySchemes".to_string(), security_schemes);
        }
    }

    Html(Scalar::new(openapi).to_html())
}

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::endpoint::root::root,
        crate::endpoint::health::health_check,
        crate::endpoint::weather::get_weather_forecasts,
        crate::endpoint::weather::get_weather_forecast,
        crate::endpoint::weather::create_weather_forecast,
        crate::endpoint::weather::update_weather_forecast,
        crate::endpoint::weather::delete_weather_forecast,
        crate::endpoint::auth::login
    ),
    components(
        schemas(
            WeatherForecast,
            CreateWeatherForecast,
            LoginRequest,
            LoginResponse,
            Response<LoginResponse>,
            Response<WeatherForecast>,
            Response<Vec<WeatherForecast>>
        )
    ),
    tags(
        (name = "Health", description = "Public endpoints for the welcome message and server status."),
        (name = "Authentication", description = "JWT issuance for access to protected endpoints."),
        (name = "Weather Forecast", description = "Reading, creating, updating, and deleting forecasts.")
    ),
    info(
        title = "Scalar API",
        version = "0.1.0",
        description = concat!(
            "A Rust study REST API for managing weather forecasts. ",
            "It includes JWT authentication, a health check, and interactive Scalar documentation. ",
            "The docs are protected with Basic Auth; forecast endpoints use Bearer JWT."
        )
    )
)]
struct ApiDoc;

/// Registers the route that serves the Scalar documentation on the application router.
pub fn scalar_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new().route("/scalar", get(scalar_docs))
}
