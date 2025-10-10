mod api;
mod config;

use axum::{
    response::Json,
    routing::get,
    Router,
};
use config::Config;
use api::accounts::configure_accounts_routes;
use log::info;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;

use crate::config::DatabaseConfig;
use anyhow::Result;
use google_cloud_spanner::client::{Client, ClientConfig};
use std::env;

#[derive(Clone)]
pub struct AppState {
    pub spanner_client: Client,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    // Load configuration
    let config = Config::from_env().expect("Failed to load configuration");
    info!("Starting server with config: {:?}", config);

    // Create Spanner client
    let spanner_client = create_spanner_client(&config.database)
        .await
        .expect("Failed to create Spanner client");

    let app_state = AppState { spanner_client };

    info!(
        "Starting server at http://{}:{}",
        config.server.host, config.server.port
    );

    // Build the application with routes and middleware
    let app = Router::new()
        .route("/health", get(health_check))
        .merge(configure_accounts_routes())
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
        )
        .with_state(app_state);

    // Start HTTP server
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.server.host, config.server.port))
        .await?;
    
    info!("Server listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    
    Ok(())
}

pub async fn create_spanner_client(config: &DatabaseConfig) -> Result<Client> {
    // Set the emulator host if provided
    if let Some(emulator_host) = &config.emulator_host {
        env::set_var("SPANNER_EMULATOR_HOST", emulator_host);
    }

    let database_name = format!(
        "projects/{}/instances/{}/databases/{}",
        config.project_id, config.instance_id, config.database_id
    );

    let client = Client::new(database_name, ClientConfig::default()).await?;
    Ok(client)
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "service": "api"
    }))
}
