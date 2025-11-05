use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use crate::prelude::credential_type::CredentialType;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credential {
    pub id: Uuid,
    pub user_id: Uuid,
    pub credential_type: CredentialType,
    pub hash: String, //PHC string
    pub config_json: Value,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}
