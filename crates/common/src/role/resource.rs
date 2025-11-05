use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub typ: String,
    pub identifier: Option<String>,
    pub owner_client_id: Option<Uuid>,
    pub attributes_json: Value,
}
