use serde::{Serialize, Deserialize};
use serde_json::Value;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientJwks {
    pub id: Uuid,
    pub client_id: Uuid,
    pub jwk_set_json: Value,
    pub added_at: DateTime<Utc>,
    pub retired_at: Option<DateTime<Utc>>,
}
