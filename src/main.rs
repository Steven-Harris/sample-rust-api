#[macro_use]
extern crate rocket;

mod api;
mod config;

use crate::config::DatabaseConfig;
use api::accounts::accoount_routes;
use config::Config;
use google_cloud_spanner::client::{Client, ClientConfig};
use log::info;
use rocket::serde::json::Json;
use std::env;

pub struct AppState {
    pub spanner_client: Client,
}

#[launch]
async fn rocket() -> _ {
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

    let figment = rocket::Config::figment()
        .merge(("address", config.server.host.clone()))
        .merge(("port", config.server.port));

    rocket::custom(figment)
        .mount("/", routes![health_check])
        .mount("/", accoount_routes())
        .manage(app_state)
}

pub async fn create_spanner_client(config: &DatabaseConfig) -> anyhow::Result<Client> {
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

#[get("/health")]
async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "service": "api"
    }))
}
