use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientRedirectUri {
    pub id: Uuid,
    pub client_id: Uuid,
    pub uri: String,
}