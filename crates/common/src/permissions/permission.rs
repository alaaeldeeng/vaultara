use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub resource_id: Option<Uuid>,
    pub action_id: Option<Uuid>,
    pub condition_expr: Option<String>,
}
