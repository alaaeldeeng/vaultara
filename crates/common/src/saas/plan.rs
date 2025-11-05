use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::status::Status;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: Uuid,
    pub name: String,
    pub limits_json: Value,
    pub price_cents: i64,
    pub currency: String,
    pub status: Status
}
