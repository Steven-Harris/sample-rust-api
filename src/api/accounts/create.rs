use crate::api::accounts::models::{Account, AccountType, AccountStatus};
use crate::api::responses::ProblemDetails;
use crate::AppState;
use rocket::{serde::json::Json, State, http::Status};
use anyhow::Result;
use google_cloud_spanner::{client::Client, mutation::insert_or_update, value::CommitTimestamp};
use log::{error, info};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountRequest {
    pub name: String,
    pub email: String,
    #[serde(default = "default_account_type")]
    pub account_type: AccountType,
    #[serde(default = "default_account_status")]
    pub status: AccountStatus,
}

fn default_account_type() -> AccountType {
    AccountType::Standard
}

fn default_account_status() -> AccountStatus {
    AccountStatus::Active
}

#[post("/api/accounts", data = "<request>")]
pub async fn create_account(
    state: &State<AppState>,
    request: Json<CreateAccountRequest>,
) -> Result<(Status, Json<Account>), (Status, Json<ProblemDetails>)> {
    info!("Creating account: {}", request.email);

    let repository = CreateAccountRepository::new(state.spanner_client.clone());
    
    match repository.create_account(request.into_inner()).await {
        Ok(account) => {
            info!("Successfully created account with ID: {}", account.id);
            Ok((Status::Created, Json(account)))
        }
        Err(err) => {
            error!("Failed to create account: {}", err);
            let problem = ProblemDetails::bad_request("Failed to create account".to_string())
                .with_detail(err.to_string());
            Err((Status::BadRequest, Json(problem)))
        }
    }
}

// Repository implementation
#[derive(Clone)]
pub struct CreateAccountRepository {
    client: Client,
}

impl CreateAccountRepository {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn create_account(&self, request: CreateAccountRequest) -> Result<Account> {
        let account = Account::new(
            request.name,
            request.email,
            request.account_type,
            request.status,
        );

        // Use mutation for simple insert - much cleaner than raw SQL
        let mutation = insert_or_update(
            "Accounts", 
            &["id", "name", "email", "account_type", "status", "created_at", "updated_at"], 
            &[
                &account.id, 
                &account.name, 
                &account.email, 
                &account.account_type.to_string(),
                &account.status.to_string(),
                &CommitTimestamp::new(),
                &CommitTimestamp::new()
            ]
        );

        let _commit_timestamp = self.client.apply(vec![mutation]).await?;

        info!("Created account with ID: {}", account.id);
        Ok(account)
    }
}