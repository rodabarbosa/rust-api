use axum::{routing::get, Router, response::Html};
use serde_json;
use utoipa::OpenApi;
use utoipa_scalar::Scalar;

// Re-export for OpenAPI documentation
pub use crate::endpoint::auth::{LoginRequest, LoginResponse};
pub use crate::endpoint::weather::{WeatherForecast, CreateWeatherForecast};

async fn scalar_docs() -> Html<String> {
    Html(Scalar::new(serde_json::to_value(ApiDoc::openapi()).unwrap()).to_html())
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
    components(schemas(WeatherForecast, CreateWeatherForecast, LoginRequest, LoginResponse)),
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
