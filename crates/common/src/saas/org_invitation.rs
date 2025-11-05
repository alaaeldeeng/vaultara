use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrgInvitation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub inviter_user_id: Option<Uuid>,
    pub role_seed_json: Option<Value>,
    pub sent_at: Option<DateTime<Utc>>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub expired_at: Option<DateTime<Utc>>,
}
