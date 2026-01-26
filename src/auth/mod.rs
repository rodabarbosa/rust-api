use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // subject (user)
    pub exp: usize,  // expiration time
}

#[derive(Clone)]
pub struct AuthState {
    pub user: String,
    pub password: String,
    pub jwt_secret: String,
}

impl AuthState {
    pub fn new() -> Self {
        let user = env::var("USER").expect("USER must be set");
        let password = env::var("PASSWORD").expect("PASSWORD must be set");
        let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        Self {
            user,
            password,
            jwt_secret,
        }
    }
}

pub static AUTH_STATE: Lazy<AuthState> = Lazy::new(|| AuthState::new());

pub async fn auth_middleware(mut req: Request, next: Next) -> Response {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    let unauthorized_message = "401 Unauthorized access";
    let token = match auth_header {
        Some(header) => {
            if let Some(token) = header.strip_prefix("Bearer ") {
                token
            } else {
                return (StatusCode::UNAUTHORIZED, unauthorized_message).into_response();
            }
        }
        None => return (StatusCode::UNAUTHORIZED, unauthorized_message).into_response(),
    };

    let token_data = match decode::<Claims>(
        token,
        &DecodingKey::from_secret(AUTH_STATE.jwt_secret.as_ref()),
        &Validation::default(),
    ) {
        Ok(data) => data,
        Err(_) => return (StatusCode::UNAUTHORIZED, unauthorized_message).into_response(),
    };

    req.extensions_mut().insert(token_data.claims.sub);

    next.run(req).await
}
