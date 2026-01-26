use axum::{
    body,
    extract::{Path, Request, State},
    http::{self, StatusCode},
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
    responses(
        (status = 200, description = "List all weather forecasts", body = Vec<WeatherForecast>)
    )
)]
pub async fn get_weather_forecasts(
    State(state): State<crate::endpoint::CombinedState>,
) -> Result<Json<Vec<WeatherForecast>>, StatusCode> {
    let forecasts = state.weather_state.forecasts.read().await;
    let forecasts_vec: Vec<WeatherForecast> = forecasts.values().cloned().collect();
    Ok(Json(forecasts_vec))
}

#[utoipa::path(
    get,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    params(("id" = String, Path, description = "Weather forecast ID")),
    responses(
        (status = 200, description = "Weather forecast found", body = WeatherForecast),
        (status = 404, description = "Weather forecast not found")
    )
)]
pub async fn get_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
) -> Result<Json<WeatherForecast>, StatusCode> {
    let forecasts = state.weather_state.forecasts.read().await;
    match forecasts.get(&id) {
        Some(forecast) => Ok(Json(forecast.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[utoipa::path(
    post,
    path = "/weatherforecast",
    tag = "Weather Forecast",
    request_body = CreateWeatherForecast,
    responses(
        (status = 201, description = "Weather forecast created", body = WeatherForecast),
        (status = 400, description = "Invalid input")
    )
)]
pub async fn create_weather_forecast(
    State(state): State<crate::endpoint::CombinedState>,
    req: Request,
) -> Result<(StatusCode, Json<WeatherForecast>), StatusCode> {
    // Manually deserialize the JSON body
    let body = req.into_body();
    let bytes = body::to_bytes(body, usize::MAX).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    let create_forecast: CreateWeatherForecast = serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;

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
    Ok((StatusCode::CREATED, Json(forecast)))
}

#[utoipa::path(
    put,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    params(("id" = String, Path, description = "Weather forecast ID")),
    request_body = WeatherForecast,
    responses(
        (status = 200, description = "Weather forecast updated", body = WeatherForecast),
        (status = 404, description = "Weather forecast not found")
    )
)]
pub async fn update_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
    req: Request,
) -> Result<Json<WeatherForecast>, StatusCode> {
    // Manually deserialize the JSON body
    let body = req.into_body();
    let bytes = body::to_bytes(body, usize::MAX).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    let mut forecast: WeatherForecast = serde_json::from_slice(&bytes).map_err(|_| StatusCode::BAD_REQUEST)?;

    let mut forecasts = state.weather_state.forecasts.write().await;

    if !forecasts.contains_key(&id) {
        return Err(StatusCode::NOT_FOUND);
    }

    forecast.id = id.clone();
    forecasts.insert(id, forecast.clone());
    Ok(Json(forecast))
}

#[utoipa::path(
    delete,
    path = "/weatherforecast/{id}",
    tag = "Weather Forecast",
    params(("id" = String, Path, description = "Weather forecast ID")),
    responses(
        (status = 200, description = "Weather forecast deleted"),
        (status = 404, description = "Weather forecast not found")
    )
)]
pub async fn delete_weather_forecast(
    Path(id): Path<String>,
    State(state): State<crate::endpoint::CombinedState>,
) -> Result<StatusCode, StatusCode> {
    let mut forecasts = state.weather_state.forecasts.write().await;

    if forecasts.remove(&id).is_some() {
        Ok(StatusCode::OK)
    } else {
        Err(StatusCode::NOT_FOUND)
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