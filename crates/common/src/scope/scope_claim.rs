use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopeClaim {
    pub id: Uuid,
    pub scope_id: Uuid,
    pub claim_name: String,
    pub source_expr: Option<String>,
}
