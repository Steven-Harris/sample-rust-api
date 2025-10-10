use crate::api::accounts::models::{Account, AccountType, AccountStatus};
use crate::api::responses::ProblemDetails;
use crate::AppState;
use axum::{extract::{Query, State}, http::StatusCode, response::Json};
use anyhow::Result;
use google_cloud_spanner::{client::Client, statement::Statement, reader::AsyncIterator};
use log::{error, info};
use serde::Deserialize;
use std::str::FromStr;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetAccountsQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub account_type: Option<String>,
}

pub async fn get_accounts(
    State(app_state): State<AppState>,
    Query(query): Query<GetAccountsQuery>,
) -> Result<Json<Vec<Account>>, (StatusCode, Json<ProblemDetails>)> {
    info!("Getting accounts with params: {:?}", query);

    let repository = GetAccountsRepository::new(app_state.spanner_client.clone());
    
    // If account_type filter is provided, use that specific query
    if let Some(account_type_str) = &query.account_type {
        match account_type_str.parse::<AccountType>() {
            Ok(account_type) => {
                match repository.get_accounts_by_type(account_type).await {
                    Ok(accounts) => {
                        Ok(Json(accounts))
                    }
                    Err(err) => {
                        error!("Failed to get accounts by type: {}", err);
                        let problem = ProblemDetails::internal_server_error("Failed to get accounts".to_string())
                            .with_detail(err.to_string());
                        Err((StatusCode::INTERNAL_SERVER_ERROR, Json(problem)))
                    }
                }
            }
            Err(err) => {
                let problem = ProblemDetails::bad_request("Invalid account type".to_string())
                    .with_detail(err.to_string());
                Err((StatusCode::BAD_REQUEST, Json(problem)))
            }
        }
    } else {
        // Get all accounts with pagination
        match repository.get_all_accounts(query.limit, query.offset).await {
            Ok(accounts) => {
                Ok(Json(accounts))
            }
            Err(err) => {
                error!("Failed to get accounts: {}", err);
                let problem = ProblemDetails::internal_server_error("Failed to get accounts".to_string())
                    .with_detail(err.to_string());
                Err((StatusCode::INTERNAL_SERVER_ERROR, Json(problem)))
            }
        }
    }
}

// Repository implementation
#[derive(Clone)]
pub struct GetAccountsRepository {
    client: Client,
}

impl GetAccountsRepository {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn get_all_accounts(&self, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Account>> {
        let mut tx = self.client.single().await?;
        
        let limit = limit.unwrap_or(100);
        let offset = offset.unwrap_or(0);
        
        let mut stmt = Statement::new(
            "SELECT id, name, email, account_type, status, created_at, updated_at 
             FROM Accounts 
             ORDER BY created_at DESC 
             LIMIT @limit OFFSET @offset"
        );
        stmt.add_param("limit", &limit);
        stmt.add_param("offset", &offset);

        let mut iter = tx.query(stmt).await?;
        let mut accounts = Vec::new();

        while let Some(row) = iter.next().await.map_err(|e| anyhow::anyhow!("Query error: {}", e))? {
            let account = Account {
                id: row.column_by_name("id")?,
                name: row.column_by_name("name")?,
                email: row.column_by_name("email")?,
                account_type: AccountType::from_str(&row.column_by_name::<String>("account_type")?)
                    .map_err(|e| anyhow::anyhow!(e))?,
                status: AccountStatus::from_str(&row.column_by_name::<String>("status")?)
                    .map_err(|e| anyhow::anyhow!(e))?,
                created_at: row.column_by_name("created_at")?,
                updated_at: row.column_by_name("updated_at")?,
            };
            accounts.push(account);
        }

        Ok(accounts)
    }

    pub async fn get_accounts_by_type(&self, account_type: AccountType) -> Result<Vec<Account>> {
        let mut tx = self.client.single().await?;
        
        let mut stmt = Statement::new(
            "SELECT id, name, email, account_type, status, created_at, updated_at 
             FROM Accounts 
             WHERE account_type = @account_type 
             ORDER BY created_at DESC"
        );
        stmt.add_param("account_type", &account_type.to_string());

        let mut iter = tx.query(stmt).await?;
        let mut accounts = Vec::new();

        while let Some(row) = iter.next().await.map_err(|e| anyhow::anyhow!("Query error: {}", e))? {
            let account = Account {
                id: row.column_by_name("id")?,
                name: row.column_by_name("name")?,
                email: row.column_by_name("email")?,
                account_type: AccountType::from_str(&row.column_by_name::<String>("account_type")?)
                    .map_err(|e| anyhow::anyhow!(e))?,
                status: AccountStatus::from_str(&row.column_by_name::<String>("status")?)
                    .map_err(|e| anyhow::anyhow!(e))?,
                created_at: row.column_by_name("created_at")?,
                updated_at: row.column_by_name("updated_at")?,
            };
            accounts.push(account);
        }

        Ok(accounts)
    }
}