use axum::Router;

mod auth;
mod endpoint;
mod ui;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    println!("Current dir: {:?}", std::env::current_dir());
    println!("USER: {:?}", std::env::var("USER"));
    // Fallback
    if std::env::var("USER").is_err() {
        std::env::set_var("USER", "admin");
        std::env::set_var("PASSWORD", "admin");
        std::env::set_var("JWT_SECRET", "your-secret-key-here");
    }
    if std::env::var("DOC_USER").is_err() {
        std::env::set_var("DOC_USER", "docuser");
    }
    if std::env::var("DOC_PASS").is_err() {
        std::env::set_var("DOC_PASS", "docpass");
    }
    // Create shared state
    let state = endpoint::CombinedState::new();

    // Define Routes
    let app = Router::new()
        .merge(endpoint::root_routes())
        .merge(endpoint::health_routes())
        .merge(endpoint::auth_routes())
        .merge(endpoint::weather_routes().layer(axum::middleware::from_fn(auth::auth_middleware)))
        .merge(ui::scalar_routes().layer(axum::middleware::from_fn(auth::basic_auth_middleware)))
        .with_state(state);

    println!("Running on http://localhost:3000");
    println!("API docs available at http://localhost:3000/scalar");

    // Start Server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
