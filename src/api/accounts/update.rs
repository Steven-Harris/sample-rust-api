use crate::api::accounts::models::{Account, AccountType, AccountStatus};
use crate::api::responses::ProblemDetails;
use crate::AppState;
use axum::{extract::{Path, State}, http::StatusCode, response::Json};
use anyhow::Result;
use google_cloud_spanner::{client::Client, statement::Statement, reader::AsyncIterator, mutation::update, value::CommitTimestamp};
use log::{error, info};
use serde::Deserialize;
use std::str::FromStr;

// Custom error type for transaction context
#[derive(Debug, thiserror::Error)]
enum TransactionError {
    #[error(transparent)]
    Spanner(#[from] google_cloud_spanner::client::Error),
    #[error(transparent)]
    Session(#[from] google_cloud_spanner::session::SessionError),
    #[error(transparent)]
    Anyhow(#[from] anyhow::Error),
}

impl From<google_cloud_gax::grpc::Status> for TransactionError {
    fn from(status: google_cloud_gax::grpc::Status) -> Self {
        Self::Spanner(google_cloud_spanner::client::Error::GRPC(status))
    }
}

impl google_cloud_gax::retry::TryAs<google_cloud_gax::grpc::Status> for TransactionError {
    fn try_as(&self) -> Option<&google_cloud_gax::grpc::Status> {
        match self {
            TransactionError::Spanner(google_cloud_spanner::client::Error::GRPC(status)) => Some(status),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub account_type: Option<AccountType>,
    pub status: Option<AccountStatus>,
}

pub async fn update_account(
    State(app_state): State<AppState>,
    Path(account_id): Path<String>,
    Json(request): Json<UpdateAccountRequest>,
) -> Result<StatusCode, (StatusCode, Json<ProblemDetails>)> {
    info!("Updating account with ID: {}", account_id);

    let repository = UpdateAccountRepository::new(app_state.spanner_client.clone());
    
    match repository.update_account(&account_id, request).await {
        Ok(true) => {
            info!("Successfully updated account with ID: {}", account_id);
            Ok(StatusCode::NO_CONTENT)
        }
        Ok(false) => {
            let problem = ProblemDetails::not_found("Account not found".to_string());
            Err((StatusCode::NOT_FOUND, Json(problem)))
        }
        Err(err) => {
            error!("Failed to update account {}: {}", account_id, err);
            let problem = ProblemDetails::internal_server_error("Failed to update account".to_string())
                .with_detail(err.to_string());
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(problem)))
        }
    }
}

// Repository implementation
#[derive(Clone)]
pub struct UpdateAccountRepository {
    client: Client,
}

impl UpdateAccountRepository {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn update_account(&self, account_id: &str, request: UpdateAccountRequest) -> Result<bool> {
        // Use read-write transaction to ensure atomicity
        let account_id_str = account_id.to_string();
        let account_id_for_logging = account_id.to_string();
        let client = self.client.clone();
        
        let result = client.read_write_transaction(move |tx| {
            let account_id = account_id_str.clone();
            let request = request.clone();
            
            Box::pin(async move {
                // Read the account within the transaction (holds lock)
                let mut stmt = Statement::new(
                    "SELECT id, name, email, account_type, status, created_at, updated_at 
                     FROM Accounts 
                     WHERE id = @id"
                );
                stmt.add_param("id", &account_id);

                let mut iter = tx.query(stmt).await.map_err(|e| anyhow::anyhow!("Query failed: {}", e))?;
                
                if let Some(row) = iter.next().await.map_err(|e| anyhow::anyhow!("Row iteration failed: {}", e))? {
                    // Account exists, parse it
                    let mut account = Account {
                        id: row.column_by_name("id").map_err(|e| anyhow::anyhow!("id column: {}", e))?,
                        name: row.column_by_name("name").map_err(|e| anyhow::anyhow!("name column: {}", e))?,
                        email: row.column_by_name("email").map_err(|e| anyhow::anyhow!("email column: {}", e))?,
                        account_type: AccountType::from_str(&row.column_by_name::<String>("account_type")
                            .map_err(|e| anyhow::anyhow!("account_type column: {}", e))?)
                            .map_err(|e| anyhow::anyhow!("Invalid account type: {}", e))?,
                        status: AccountStatus::from_str(&row.column_by_name::<String>("status")
                            .map_err(|e| anyhow::anyhow!("status column: {}", e))?)
                            .map_err(|e| anyhow::anyhow!("Invalid status: {}", e))?,
                        created_at: row.column_by_name("created_at").map_err(|e| anyhow::anyhow!("created_at column: {}", e))?,
                        updated_at: row.column_by_name("updated_at").map_err(|e| anyhow::anyhow!("updated_at column: {}", e))?,
                    };

                    // Update the account fields
                    account.update_fields(
                        request.name,
                        request.email,
                        request.account_type,
                        request.status,
                    );

                    // Apply update mutation within the same transaction
                    let mutation = update(
                        "Accounts", 
                        &["id", "name", "email", "account_type", "status", "updated_at"], 
                        &[
                            &account.id, 
                            &account.name, 
                            &account.email, 
                            &account.account_type.to_string(),
                            &account.status.to_string(),
                            &CommitTimestamp::new(),
                        ]
                    );
                    
                    tx.buffer_write(vec![mutation]);
                    Ok::<bool, TransactionError>(true)
                } else {
                    // Account not found
                    Ok::<bool, TransactionError>(false)
                }
            })
        }).await;

        match result {
            Ok((_timestamp, updated)) => {
                if updated {
                    info!("Updated account with ID: {}", account_id_for_logging);
                }
                Ok(updated)
            }
            Err(e) => Err(anyhow::anyhow!("Transaction failed: {}", e))
        }
    }
}