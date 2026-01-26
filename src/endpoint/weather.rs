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

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct WeatherForecast {
    pub id: String,
    pub date: String,
    pub temperature_c: i32,
    pub summary: String,
}

#[derive(Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateWeatherForecast {
    pub date: String,
    pub temperature_c: i32,
    pub summary: String,
}

#[derive(Clone)]
pub struct AppState {
    pub forecasts: Arc<RwLock<HashMap<String, WeatherForecast>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            forecasts: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[utoipa::path(
    get,
    path = "/weatherforecast",
    tag = "Weather Forecast",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List all weather forecasts", body = Response<Vec<WeatherForecast>>),
        (status = 401, description = "Unauthorized", body = Response<Vec<WeatherForecast>>)
    )
)]
pub async fn get_weather_forecasts(
    State(state): State<crate::endpoint::CombinedState>,
) -> (StatusCode, Json<Response<Vec<WeatherForecast>>>) {
    let forecasts = state.weather_state.forecasts.read().await;
    let forecasts_vec: Vec<WeatherForecast> = forecasts.values().cloned().collect();
    (StatusCode::OK, Json(Response {
        data: Some(forecasts_vec),
        error: None,
    }))
}

#[utoipa::path(
    get,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "Weather forecast ID")),
    responses(
        (status = 200, description = "Weather forecast found", body = Response<WeatherForecast>),
        (status = 401, description = "Unauthorized", body = Response<WeatherForecast>),
        (status = 404, description = "Weather forecast not found", body = Response<WeatherForecast>)
    )
)]
pub async fn get_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
) -> (StatusCode, Json<Response<WeatherForecast>>) {
    let forecasts = state.weather_state.forecasts.read().await;
    match forecasts.get(&id) {
        Some(forecast) => (StatusCode::OK, Json(Response {
            data: Some(forecast.clone()),
            error: None,
        })),
        None => (StatusCode::NOT_FOUND, Json(Response {
            data: None,
            error: Some("Weather forecast not found".to_string()),
        })),
    }
}

#[utoipa::path(
    post,
    path = "/weatherforecast",
    tag = "Weather Forecast",
    security(("bearer_auth" = [])),
    request_body = CreateWeatherForecast,
    responses(
        (status = 201, description = "Weather forecast created", body = Response<WeatherForecast>),
        (status = 401, description = "Unauthorized", body = Response<WeatherForecast>),
        (status = 400, description = "Invalid input", body = Response<WeatherForecast>)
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
        Err(_) => return (StatusCode::BAD_REQUEST, Json(Response {
            data: None,
            error: Some("Failed to read request body".to_string()),
        })),
    };
    let create_forecast: CreateWeatherForecast = match serde_json::from_slice(&bytes) {
        Ok(cf) => cf,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(Response {
            data: None,
            error: Some("Invalid JSON".to_string()),
        })),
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
    (StatusCode::CREATED, Json(Response {
        data: Some(forecast),
        error: None,
    }))
}

#[utoipa::path(
    put,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "Weather forecast ID")),
    request_body = WeatherForecast,
    responses(
        (status = 200, description = "Weather forecast updated", body = Response<WeatherForecast>),
        (status = 400, description = "Invalid input", body = Response<WeatherForecast>),
        (status = 401, description = "Unauthorized", body = Response<WeatherForecast>),
        (status = 404, description = "Weather forecast not found", body = Response<WeatherForecast>)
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
        Err(_) => return (StatusCode::BAD_REQUEST, Json(Response {
            data: None,
            error: Some("Failed to read request body".to_string()),
        })),
    };
    let mut forecast: WeatherForecast = match serde_json::from_slice(&bytes) {
        Ok(f) => f,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(Response {
            data: None,
            error: Some("Invalid JSON".to_string()),
        })),
    };

    let mut forecasts = state.weather_state.forecasts.write().await;

    if !forecasts.contains_key(&id) {
        return (StatusCode::NOT_FOUND, Json(Response {
            data: None,
            error: Some("Weather forecast not found".to_string()),
        }));
    }

    forecast.id = id.clone();
    forecasts.insert(id, forecast.clone());
    (StatusCode::OK, Json(Response {
        data: Some(forecast),
        error: None,
    }))
}

#[utoipa::path(
    delete,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "Weather forecast ID")),
    responses(
        (status = 200, description = "Weather forecast deleted", body = Response<String>),
        (status = 401, description = "Unauthorized", body = Response<String>),
        (status = 404, description = "Weather forecast not found", body = Response<String>)
    )
)]
pub async fn delete_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
) -> (StatusCode, Json<Response<String>>) {
    let mut forecasts = state.weather_state.forecasts.write().await;

    if forecasts.remove(&id).is_some() {
        (StatusCode::OK, Json(Response {
            data: Some("Deleted".to_string()),
            error: None,
        }))
    } else {
        (StatusCode::NOT_FOUND, Json(Response {
            data: None,
            error: Some("Weather forecast not found".to_string()),
        }))
    }
}

pub fn weather_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new()
        .route("/weatherforecast", get(get_weather_forecasts))
        .route("/weatherforecast", post(create_weather_forecast))
        .route("/weatherforecast/:id", get(get_weather_forecast))
        .route("/weatherforecast/:id", put(update_weather_forecast))
        .route("/weatherforecast/:id", delete(delete_weather_forecast))
}