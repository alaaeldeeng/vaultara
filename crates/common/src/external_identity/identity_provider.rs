use serde::{Serialize, Deserialize};
use serde_json::Value;
use uuid::Uuid;

use crate::prelude::identity_provider_type::IdentityProviderType;
use crate::prelude::Status;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityProvider {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub typ: IdentityProviderType,
    pub name: String,
    pub config_json: Value,
    pub status: Status,
}
