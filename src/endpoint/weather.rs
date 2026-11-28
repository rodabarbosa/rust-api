use axum::{
    body,
    extract::{Path, Request, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::endpoint::Response;

/// A weather forecast stored in the application.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct WeatherForecast {
    /// Unique UUID of the forecast.
    #[schema(example = "3b241101-e2bb-4255-8caf-4136c566a962")]
    pub id: String,
    /// Forecast date as text (ISO 8601 recommended).
    #[schema(example = "2026-11-28")]
    pub date: String,
    /// Temperature in degrees Celsius.
    #[schema(example = 25)]
    pub temperature_c: i32,
    /// Short description of the weather.
    #[schema(example = "Sunny")]
    pub summary: String,
}

/// Data required to create a new weather forecast.
#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateWeatherForecast {
    /// Forecast date as text (ISO 8601 recommended).
    #[schema(example = "2026-11-28")]
    pub date: String,
    /// Temperature in degrees Celsius.
    #[schema(example = 25)]
    pub temperature_c: i32,
    /// Short description of the weather.
    #[schema(example = "Sunny")]
    pub summary: String,
}

/// Shared state that keeps forecasts in memory.
#[derive(Clone)]
pub struct AppState {
    /// Forecast map keyed by UUID, protected by an `RwLock`.
    pub forecasts: Arc<RwLock<HashMap<String, WeatherForecast>>>,
}

impl AppState {
    /// Creates an empty state with no forecasts.
    pub fn new() -> Self {
        Self {
            forecasts: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

/// Lists every stored weather forecast.
///
/// # Security
///
/// Requires a valid JWT in the `Authorization: Bearer <token>` header.
#[utoipa::path(
    get,
    path = "/weatherforecast",
    tag = "Weather Forecast",
    summary = "List forecasts",
    description = "Returns all forecasts kept in memory. Requires Bearer (JWT) authentication.",
    operation_id = "get_weather_forecasts",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Forecast list returned successfully.", body = Response<Vec<WeatherForecast>>),
        (status = 401, description = "Token missing, invalid, or expired.", body = Response<Vec<WeatherForecast>>)
    )
)]
pub async fn get_weather_forecasts(
    State(state): State<crate::endpoint::CombinedState>,
) -> (StatusCode, Json<Response<Vec<WeatherForecast>>>) {
    let forecasts = state.weather_state.forecasts.read().await;
    let forecasts_vec: Vec<WeatherForecast> = forecasts.values().cloned().collect();
    (
        StatusCode::OK,
        Json(Response {
            data: Some(forecasts_vec),
            error: None,
        }),
    )
}

/// Fetches a weather forecast by its identifier.
///
/// # Arguments
///
/// * `id` — forecast UUID supplied in the URL (`/weatherforecast/{id}`).
///
/// # Security
///
/// Requires a valid JWT in the `Authorization: Bearer <token>` header.
#[utoipa::path(
    get,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    summary = "Get forecast by ID",
    description = "Returns a single forecast identified by its UUID. Requires Bearer (JWT) authentication.",
    operation_id = "get_weather_forecast",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "UUID of the forecast to retrieve", example = "3b241101-e2bb-4255-8caf-4136c566a962")
    ),
    responses(
        (status = 200, description = "Forecast found and returned.", body = Response<WeatherForecast>),
        (status = 401, description = "Token missing, invalid, or expired.", body = Response<WeatherForecast>),
        (status = 404, description = "No forecast exists with the given ID.", body = Response<WeatherForecast>)
    )
)]
pub async fn get_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
) -> (StatusCode, Json<Response<WeatherForecast>>) {
    let forecasts = state.weather_state.forecasts.read().await;
    match forecasts.get(&id) {
        Some(forecast) => (
            StatusCode::OK,
            Json(Response {
                data: Some(forecast.clone()),
                error: None,
            }),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(Response {
                data: None,
                error: Some("Weather forecast not found".to_string()),
            }),
        ),
    }
}

/// Creates a new weather forecast.
///
/// # Arguments
///
/// * `req` — request whose JSON body contains `date`, `temperature_c`, and `summary`
///   (`CreateWeatherForecast`). The `id` is generated automatically as a UUID.
///
/// # Security
///
/// Requires a valid JWT in the `Authorization: Bearer <token>` header.
#[utoipa::path(
    post,
    path = "/weatherforecast",
    tag = "Weather Forecast",
    summary = "Create forecast",
    description = "Stores a new forecast in memory and returns it with its generated ID. Requires Bearer (JWT) authentication.",
    operation_id = "create_weather_forecast",
    security(("bearer_auth" = [])),
    request_body(
        content = CreateWeatherForecast,
        description = "Forecast data: date (text), temperature_c (integer), and summary (text).",
        content_type = "application/json"
    ),
    responses(
        (status = 201, description = "Forecast created and returned with its ID.", body = Response<WeatherForecast>),
        (status = 400, description = "Invalid request body or malformed JSON.", body = Response<WeatherForecast>),
        (status = 401, description = "Token missing, invalid, or expired.", body = Response<WeatherForecast>)
    )
)]
pub async fn create_weather_forecast(
    State(state): State<crate::endpoint::CombinedState>,
    req: Request,
) -> (StatusCode, Json<Response<WeatherForecast>>) {
    // Manually deserialize the JSON body
    let body = req.into_body();
    let bytes = match body::to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(Response {
                    data: None,
                    error: Some("Failed to read request body".to_string()),
                }),
            )
        }
    };
    let create_forecast: CreateWeatherForecast = match serde_json::from_slice(&bytes) {
        Ok(cf) => cf,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(Response {
                    data: None,
                    error: Some("Invalid JSON".to_string()),
                }),
            )
        }
    };

    let mut forecasts = state.weather_state.forecasts.write().await;

    // Generate a new GUID for the forecast
    let id = Uuid::new_v4().to_string();

    let forecast = WeatherForecast {
        id: id.clone(),
        date: create_forecast.date,
        temperature_c: create_forecast.temperature_c,
        summary: create_forecast.summary,
    };

    forecasts.insert(id, forecast.clone());
    (
        StatusCode::CREATED,
        Json(Response {
            data: Some(forecast),
            error: None,
        }),
    )
}

/// Updates an existing weather forecast.
///
/// # Arguments
///
/// * `id` — forecast UUID supplied in the URL (`/weatherforecast/{id}`).
/// * `req` — JSON body with `date`, `temperature_c`, and `summary` (`WeatherForecast`).
///   The body `id` is replaced with the URL `id`.
///
/// # Security
///
/// Requires a valid JWT in the `Authorization: Bearer <token>` header.
#[utoipa::path(
    put,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    summary = "Update forecast",
    description = "Replaces the data of an existing forecast identified by UUID. Requires Bearer (JWT) authentication.",
    operation_id = "update_weather_forecast",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "UUID of the forecast to update", example = "3b241101-e2bb-4255-8caf-4136c566a962")
    ),
    request_body(
        content = WeatherForecast,
        description = "Complete forecast data: date, temperature_c, and summary.",
        content_type = "application/json"
    ),
    responses(
        (status = 200, description = "Forecast updated and returned.", body = Response<WeatherForecast>),
        (status = 400, description = "Invalid request body or malformed JSON.", body = Response<WeatherForecast>),
        (status = 401, description = "Token missing, invalid, or expired.", body = Response<WeatherForecast>),
        (status = 404, description = "No forecast exists with the given ID.", body = Response<WeatherForecast>)
    )
)]
pub async fn update_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
    req: Request,
) -> (StatusCode, Json<Response<WeatherForecast>>) {
    // Manually deserialize the JSON body
    let body = req.into_body();
    let bytes = match body::to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(Response {
                    data: None,
                    error: Some("Failed to read request body".to_string()),
                }),
            )
        }
    };
    let mut forecast: WeatherForecast = match serde_json::from_slice(&bytes) {
        Ok(f) => f,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(Response {
                    data: None,
                    error: Some("Invalid JSON".to_string()),
                }),
            )
        }
    };

    let mut forecasts = state.weather_state.forecasts.write().await;

    if !forecasts.contains_key(&id) {
        return (
            StatusCode::NOT_FOUND,
            Json(Response {
                data: None,
                error: Some("Weather forecast not found".to_string()),
            }),
        );
    }

    forecast.id = id.clone();
    forecasts.insert(id, forecast.clone());
    (
        StatusCode::OK,
        Json(Response {
            data: Some(forecast),
            error: None,
        }),
    )
}

/// Deletes an existing weather forecast.
///
/// # Arguments
///
/// * `id` — forecast UUID supplied in the URL (`/weatherforecast/{id}`).
///
/// # Security
///
/// Requires a valid JWT in the `Authorization: Bearer <token>` header.
#[utoipa::path(
    delete,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    summary = "Delete forecast",
    description = "Permanently removes the forecast identified by UUID. Requires Bearer (JWT) authentication.",
    operation_id = "delete_weather_forecast",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "UUID of the forecast to delete", example = "3b241101-e2bb-4255-8caf-4136c566a962")
    ),
    responses(
        (status = 200, description = "Forecast deleted successfully.", body = Response<String>),
        (status = 401, description = "Token missing, invalid, or expired.", body = Response<String>),
        (status = 404, description = "No forecast exists with the given ID.", body = Response<String>)
    )
)]
pub async fn delete_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
) -> (StatusCode, Json<Response<String>>) {
    let mut forecasts = state.weather_state.forecasts.write().await;

    if forecasts.remove(&id).is_some() {
        (
            StatusCode::OK,
            Json(Response {
                data: Some("Deleted".to_string()),
                error: None,
            }),
        )
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(Response {
                data: None,
                error: Some("Weather forecast not found".to_string()),
            }),
        )
    }
}

/// Registers the forecast CRUD routes on the application router.
pub fn weather_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new()
        .route("/weatherforecast", get(get_weather_forecasts))
        .route("/weatherforecast", post(create_weather_forecast))
        .route("/weatherforecast/{id}", get(get_weather_forecast))
        .route("/weatherforecast/{id}", put(update_weather_forecast))
        .route("/weatherforecast/{id}", delete(delete_weather_forecast))
}
