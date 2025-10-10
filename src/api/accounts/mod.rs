pub mod models;
pub mod create;
pub mod get_account;
pub mod get_accounts;
pub mod update;
pub mod delete;

use actix_web::web;

pub fn configure_accounts_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(create::create_account)
       .service(get_account::get_account)
       .service(get_accounts::get_accounts)
       .service(update::update_account)
       .service(delete::delete_account);
}