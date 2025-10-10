use serde::{Deserialize, Serialize};
use uuid::Uuid;
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Standard,
    Premium,
    Enterprise,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    Active,
    Inactive,
    Suspended,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub name: String,
    pub email: String,
    pub account_type: AccountType,
    pub status: AccountStatus,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl Account {
    pub fn new(name: String, email: String, account_type: AccountType, status: AccountStatus) -> Self {
        let now = OffsetDateTime::now_utc();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            email,
            account_type,
            status,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update_fields(
        &mut self,
        name: Option<String>,
        email: Option<String>,
        account_type: Option<AccountType>,
        status: Option<AccountStatus>,
    ) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(email) = email {
            self.email = email;
        }
        if let Some(account_type) = account_type {
            self.account_type = account_type;
        }
        if let Some(status) = status {
            self.status = status;
        }
        self.updated_at = OffsetDateTime::now_utc();
    }
}

impl ToString for AccountType {
    fn to_string(&self) -> String {
        match self {
            AccountType::Standard => "standard".to_string(),
            AccountType::Premium => "premium".to_string(),
            AccountType::Enterprise => "enterprise".to_string(),
        }
    }
}

impl ToString for AccountStatus {
    fn to_string(&self) -> String {
        match self {
            AccountStatus::Active => "active".to_string(),
            AccountStatus::Inactive => "inactive".to_string(),
            AccountStatus::Suspended => "suspended".to_string(),
        }
    }
}

impl std::str::FromStr for AccountType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "standard" => Ok(AccountType::Standard),
            "premium" => Ok(AccountType::Premium),
            "enterprise" => Ok(AccountType::Enterprise),
            _ => Err(format!("Invalid account type: {}", s)),
        }
    }
}

impl std::str::FromStr for AccountStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "active" => Ok(AccountStatus::Active),
            "inactive" => Ok(AccountStatus::Inactive),
            "suspended" => Ok(AccountStatus::Suspended),
            _ => Err(format!("Invalid account status: {}", s)),
        }
    }
}