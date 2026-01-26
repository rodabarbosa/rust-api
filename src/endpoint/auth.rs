use axum::{http::StatusCode, routing::post, Json, Router};
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::{Claims, AUTH_STATE};
use crate::endpoint::Response;

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    pub token: String,
    pub expiration: DateTime<Utc>,
}

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Authentication",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = Response<LoginResponse>),
        (status = 401, description = "Unauthorized", body = Response<LoginResponse>)
    )
)]
pub async fn login(Json(login_req): Json<LoginRequest>) -> (StatusCode, Json<Response<LoginResponse>>) {
    if login_req.username != AUTH_STATE.user || login_req.password != AUTH_STATE.password {
        return (StatusCode::UNAUTHORIZED, Json(Response {
            data: None,
            error: Some("Unauthorized".to_string()),
        }));
    }

    let expiration = Utc::now() + Duration::hours(24);
    let claims = Claims {
        sub: login_req.username,
        exp: expiration.timestamp() as usize,
    };

    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(AUTH_STATE.jwt_secret.as_ref()),
    ) {
        Ok(token) => token,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(Response {
            data: None,
            error: Some("Token generation failed".to_string()),
        })),
    };

    (StatusCode::OK, Json(Response {
        data: Some(LoginResponse { token, expiration }),
        error: None,
    }))
}

pub fn auth_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new().route("/auth/login", post(login))
}
