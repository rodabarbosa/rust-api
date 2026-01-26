use axum::Router;

mod endpoint;
mod ui;

#[tokio::main]
async fn main() {
    // Create shared state
    let state = endpoint::AppState::new();

    // Define Routes
    let app = Router::new()
        .merge(endpoint::health_routes())
        .merge(endpoint::weather_routes())
        .merge(ui::scalar_routes())
        .with_state(state);

    println!("Running on http://localhost:3000");
    println!("API docs available at http://localhost:3000/scalar");

    // Start Server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
