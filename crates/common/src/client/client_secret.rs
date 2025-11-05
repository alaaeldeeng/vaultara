use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime,Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientSecret {
    pub id: Uuid,
    pub client_id: Uuid,
    pub secret_hash: String,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}