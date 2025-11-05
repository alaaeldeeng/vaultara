use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaTotp {
    pub id: Uuid,
    pub user_id: Uuid,
    pub secret_encrypted: String,
    pub algo: String,
    pub period: i32,
    pub digits: i32,
    pub enabled_at: Option<DateTime<Utc>>,
    pub disabled_at: Option<DateTime<Utc>>,
}
