use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub project_id: String,
    pub instance_id: String,
    pub database_id: String,
    pub emulator_host: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        let server = ServerConfig {
            host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
        };

        let database = DatabaseConfig {
            project_id: env::var("SPANNER_PROJECT_ID").unwrap_or_else(|_| "test-project".to_string()),
            instance_id: env::var("SPANNER_INSTANCE_ID").unwrap_or_else(|_| "test-instance".to_string()),
            database_id: env::var("SPANNER_DATABASE_ID").unwrap_or_else(|_| "test-database".to_string()),
            emulator_host: env::var("SPANNER_EMULATOR_HOST").ok(),
        };

        Ok(Config {
            server,
            database,
        })
    }
}