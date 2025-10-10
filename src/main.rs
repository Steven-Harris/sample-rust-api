mod api;
mod config;

use actix_web::{middleware::Logger, web, App, HttpServer, Result as ActixResult};
use config::Config;
use api::accounts::{configure_accounts_routes};
use log::info;

use crate::config::DatabaseConfig;
use anyhow::Result;
use google_cloud_spanner::client::{Client, ClientConfig};
use std::env;


#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    // Load configuration
    let config = Config::from_env().expect("Failed to load configuration");
    info!("Starting server with config: {:?}", config);

    // Create Spanner client
    let spanner_client = create_spanner_client(&config.database)
        .await
        .expect("Failed to create Spanner client");

    info!(
        "Starting server at http://{}:{}",
        config.server.host, config.server.port
    );

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(spanner_client.clone()))
            .wrap(Logger::default())
            .configure(configure_accounts_routes)
            .route("/health", web::get().to(health_check))
    })
    .bind(format!("{}:{}", config.server.host, config.server.port))?
    .run()
    .await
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

async fn health_check() -> ActixResult<web::Json<serde_json::Value>> {
    Ok(web::Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "service": "accounts-api"
    })))
}
