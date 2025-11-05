
use serde::{Serialize, Deserialize};
use uuid::Uuid;

pub mod client_scope;
pub mod scope_claim;
pub mod user_consent;
pub mod user_consent_scope;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct  Scope {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_default: bool,
    pub system_managed: bool,
}
