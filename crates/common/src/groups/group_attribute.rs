use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupAttribute {
    pub id: Uuid,
    pub group_id: Uuid,
    pub key: String,
    pub value: String,
}
