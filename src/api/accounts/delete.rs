use crate::api::responses::ProblemDetails;
use crate::AppState;
use axum::{extract::{Path, State}, http::StatusCode, response::Json};
use anyhow::Result;
use google_cloud_spanner::{client::Client, mutation::delete as delete_mutation, key::Key};
use log::{error, info};

pub async fn delete_account(
    State(app_state): State<AppState>,
    Path(account_id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ProblemDetails>)> {
    info!("Deleting account with ID: {}", account_id);

    let repository = DeleteAccountRepository::new(app_state.spanner_client.clone());
    
    match repository.delete_account(&account_id).await {
        Ok(true) => {
            info!("Successfully deleted account with ID: {}", account_id);
            Ok(StatusCode::NO_CONTENT)
        }
        Ok(false) => {
            let problem = ProblemDetails::not_found("Account not found".to_string());
            Err((StatusCode::NOT_FOUND, Json(problem)))
        }
        Err(err) => {
            error!("Failed to delete account {}: {}", account_id, err);
            let problem = ProblemDetails::internal_server_error("Failed to delete account".to_string())
                .with_detail(err.to_string());
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(problem)))
        }
    }
}

// Repository implementation
#[derive(Clone)]
pub struct DeleteAccountRepository {
    client: Client,
}

impl DeleteAccountRepository {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn delete_account(&self, account_id: &str) -> Result<bool> {
        let mutation = delete_mutation("Accounts", Key::new(&account_id.to_string()));
        
        match self.client.apply(vec![mutation]).await {
            Ok(_) => {
                info!("Deleted account with ID: {}", account_id);
                Ok(true)
            }
            Err(err) => {
                // Check if it's a "not found" case or a real error
                if err.to_string().contains("not found") || err.to_string().contains("does not exist") {
                    Ok(false)
                } else {
                    Err(anyhow::anyhow!("Delete failed: {}", err))
                }
            }
        }
    }
}