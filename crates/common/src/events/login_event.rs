use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::events::login_event_type::LoginEventType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginEvent {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub user_id: Option<Uuid>,
    pub client_id: Option<Uuid>,
    pub typ: LoginEventType,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub metadata_json: Option<Value>,
    pub created_at: DateTime<Utc>,
}
