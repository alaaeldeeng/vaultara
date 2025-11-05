use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenBlacklist {
    pub jti: Uuid,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}
