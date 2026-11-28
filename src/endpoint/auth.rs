use axum::{http::StatusCode, routing::post, Json, Router};
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::{Claims, AUTH_STATE};
use crate::endpoint::Response;

/// Credentials submitted by the client for authentication.
#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    /// Username registered in the application.
    #[schema(example = "admin")]
    pub username: String,
    /// Password for the given username.
    #[schema(example = "admin")]
    pub password: String,
}

/// Data returned after a successful authentication.
#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    /// JWT to send in the `Authorization: Bearer <token>` header.
    #[schema(example = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...")]
    pub token: String,
    /// UTC date and time when the token expires.
    #[schema(example = "2026-11-29T12:00:00Z")]
    pub expiration: DateTime<Utc>,
}

/// Authenticates a user and issues a JWT valid for 24 hours.
///
/// # Arguments
///
/// * `login_req` — JSON body with `username` and `password` (`LoginRequest`).
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Authentication",
    summary = "Log in",
    description = concat!(
        "Validates the supplied credentials and returns a JWT valid for 24 hours. ",
        "Send the token in the Authorization header as Bearer to access protected endpoints."
    ),
    operation_id = "login",
    request_body(
        content = LoginRequest,
        description = "Access credentials: username and password.",
        content_type = "application/json"
    ),
    responses(
        (status = 200, description = "Login succeeded; token and expiration returned.", body = Response<LoginResponse>),
        (status = 401, description = "Invalid credentials.", body = Response<LoginResponse>),
        (status = 500, description = "Internal failure while generating the token.", body = Response<LoginResponse>)
    )
)]
pub async fn login(
    Json(login_req): Json<LoginRequest>,
) -> (StatusCode, Json<Response<LoginResponse>>) {
    if login_req.username != AUTH_STATE.user || login_req.password != AUTH_STATE.password {
        return (
            StatusCode::UNAUTHORIZED,
            Json(Response {
                data: None,
                error: Some("Unauthorized".to_string()),
            }),
        );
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
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(Response {
                    data: None,
                    error: Some("Token generation failed".to_string()),
                }),
            )
        }
    };

    (
        StatusCode::OK,
        Json(Response {
            data: Some(LoginResponse { token, expiration }),
            error: None,
        }),
    )
}

/// Registers the authentication routes on the application router.
pub fn auth_routes() -> Router<crate::endpoint::CombinedState> {
    Router::new().route("/auth/login", post(login))
}
