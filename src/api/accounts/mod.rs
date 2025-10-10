pub mod models;
pub mod create;
pub mod get_account;
pub mod get_accounts;
pub mod update;
pub mod delete;

use axum::{routing::get, routing::post, routing::put, routing::delete as delete_route, Router};
use crate::AppState;

pub fn configure_accounts_routes() -> Router<AppState> {
    Router::new()
        .route("/api/accounts", post(create::create_account))
        .route("/api/accounts/:id", get(get_account::get_account))
        .route("/api/accounts", get(get_accounts::get_accounts))
        .route("/api/accounts/:id", put(update::update_account))
        .route("/api/accounts/:id", delete_route(delete::delete_account))
}