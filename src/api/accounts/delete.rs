use crate::api::responses::ProblemDetails;
use actix_web::{web, HttpResponse, Result as ActixResult, delete};
use anyhow::Result;
use google_cloud_spanner::{client::Client, mutation::delete as delete_mutation, key::Key};
use log::{error, info};

#[delete("/api/accounts/{id}")]
pub async fn delete_account(
    client: web::Data<Client>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse> {
    let account_id = path.into_inner();
    info!("Deleting account with ID: {}", account_id);

    let repository = DeleteAccountRepository::new((**client).clone());
    
    match repository.delete_account(&account_id).await {
        Ok(true) => {
            info!("Successfully deleted account with ID: {}", account_id);
            Ok(HttpResponse::NoContent().finish())
        }
        Ok(false) => {
            let problem = ProblemDetails::not_found("Account not found".to_string());
            Err(problem.into())
        }
        Err(err) => {
            error!("Failed to delete account {}: {}", account_id, err);
            let problem = ProblemDetails::internal_server_error("Failed to delete account".to_string())
                .with_detail(err.to_string());
            Err(problem.into())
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