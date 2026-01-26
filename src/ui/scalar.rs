use axum::{routing::get, Router, response::Html};
use serde_json::{json, Value};
use utoipa::OpenApi;
use utoipa_scalar::Scalar;

// Re-export for OpenAPI documentation
pub use crate::endpoint::auth::{LoginRequest, LoginResponse};
pub use crate::endpoint::weather::{WeatherForecast, CreateWeatherForecast};
pub use crate::endpoint::Response;

async fn scalar_docs() -> Html<String> {
    let mut openapi: Value = serde_json::to_value(ApiDoc::openapi()).unwrap();

    // Add security scheme
    if let Some(components) = openapi.get_mut("components") {
        if let Some(components_obj) = components.as_object_mut() {
            let security_schemes = json!({
                "bearer_auth": {
                    "type": "http",
                    "scheme": "bearer"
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
        crate::endpoint::health::health_check,
        crate::endpoint::weather::get_weather_forecasts,
        crate::endpoint::weather::get_weather_forecast,
        crate::endpoint::weather::create_weather_forecast,
        crate::endpoint::weather::update_weather_forecast,
        crate::endpoint::weather::delete_weather_forecast,
        crate::endpoint::auth::login
    ),
    components(
        schemas(WeatherForecast, CreateWeatherForecast, LoginRequest, LoginResponse, Response<LoginResponse>, Response<WeatherForecast>, Response<Vec<WeatherForecast>>)
    ),
    info(
        title = "Scalar API",
        version = "0.1.0",
        description = "A API with Scalar documentation"
    )
)]
struct ApiDoc;

pub fn scalar_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new()
        .route("/scalar", get(scalar_docs))
}
