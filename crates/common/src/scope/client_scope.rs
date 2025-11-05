use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientScope {
    pub client_id: Uuid,
    pub scope_id: Uuid,
    pub consent_required: bool,
}
