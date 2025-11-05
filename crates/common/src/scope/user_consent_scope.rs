use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConsentScope {
    pub consent_id: Uuid,
    pub scope_id: Uuid,
}
