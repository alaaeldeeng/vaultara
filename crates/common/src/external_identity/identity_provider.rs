use serde::{Serialize, Deserialize};
use uuid::Uuid;

use crate::prelude::IdentityProviderType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityProvider {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub typ: IdentityProviderType,
    pub name: String,
    pub config_json: Value,
    pub status: Status,
}
