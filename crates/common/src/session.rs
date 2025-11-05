
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub user_id: Option<Uuid>,
    pub client_id: Option<Uuid>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub auth_time: Option<DateTime<Utc>>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub amr_json: Option<Value>,
    pub mfa_level: Option<String>,
    pub status: SessionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SessionStatus {
    Activate,
    Terminated,
    Expired,
}
