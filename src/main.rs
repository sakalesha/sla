use tower_http::trace::TraceLayer;
use std::net::SocketAddr;

use sla::config;
use sla::controllers;
use sla::routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env if present
    dotenvy::dotenv().ok();

    // Initialize the MongoDB connection using the config module
    let db = config::db::init_db().await?;

    // Create application state
    let state = controllers::AppState { db };

    // Build the Axum router mapping route handlers via routes module
    let app = routes::configure_routes(state)
        .layer(TraceLayer::new_for_http());

    // Read server port or default to 3000
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("Server running on http://{}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
