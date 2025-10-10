pub mod models;
pub mod create;
pub mod get_account;
pub mod get_accounts;
pub mod update;
pub mod delete;

use rocket::Route;

pub fn accoount_routes() -> Vec<Route> {
    routes![
        create::create_account,
        get_account::get_account,
        get_accounts::get_accounts,
        update::update_account,
        delete::delete_account
    ]
}