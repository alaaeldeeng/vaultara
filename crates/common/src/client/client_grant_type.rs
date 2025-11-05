use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientGrantType {
    pub client_id: Uuid,
    pub grant_type: String,
}
