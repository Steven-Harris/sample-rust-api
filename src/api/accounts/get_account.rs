use crate::api::accounts::models::{Account, AccountType, AccountStatus};
use crate::api::responses::ProblemDetails;
use crate::AppState;
use rocket::{serde::json::Json, State, http::Status};
use anyhow::Result;
use google_cloud_spanner::{client::Client, statement::Statement, reader::AsyncIterator};
use log::{error, info};
use std::str::FromStr;


#[get("/api/accounts/<account_id>")]
pub async fn get_account(
    state: &State<AppState>,
    account_id: String,
) -> Result<Json<Account>, (Status, Json<ProblemDetails>)> {
    info!("Getting account with ID: {}", account_id);

    let repository = GetAccountRepository::new(state.spanner_client.clone());
    
    match repository.get_account_by_id(&account_id).await {
        Ok(Some(account)) => {
            Ok(Json(account))
        }
        Ok(None) => {
            let problem = ProblemDetails::not_found("Account not found".to_string());
            Err((Status::NotFound, Json(problem)))
        }
        Err(err) => {
            error!("Failed to get account {}: {}", account_id, err);
            let problem = ProblemDetails::internal_server_error("Failed to get account".to_string())
                .with_detail(err.to_string());
            Err((Status::InternalServerError, Json(problem)))
        }
    }
}

// Repository implementation
#[derive(Clone)]
pub struct GetAccountRepository {
    client: Client,
}

impl GetAccountRepository {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn get_account_by_id(&self, account_id: &str) -> Result<Option<Account>> {
        let mut tx = self.client.single().await?;
        
        let mut stmt = Statement::new(
            "SELECT id, name, email, account_type, status, created_at, updated_at 
             FROM Accounts 
             WHERE id = @id"
        );
        stmt.add_param("id", &account_id.to_string());

        let mut iter = tx.query(stmt).await?;
        
        if let Some(row) = iter.next().await.map_err(|e| anyhow::anyhow!("Database query error: {}", e))? {
            let account = Account {
                id: row.column_by_name::<String>("id")?,
                name: row.column_by_name::<String>("name")?,
                email: row.column_by_name::<String>("email")?,
                account_type: AccountType::from_str(&row.column_by_name::<String>("account_type")?)
                    .map_err(|e| anyhow::anyhow!("Invalid account type: {}", e))?,
                status: AccountStatus::from_str(&row.column_by_name::<String>("status")?)
                    .map_err(|e| anyhow::anyhow!("Invalid account status: {}", e))?,
                created_at: row.column_by_name("created_at")?,
                updated_at: row.column_by_name("updated_at")?,
            };
            Ok(Some(account))
        } else {
            Ok(None)
        }
    }
}