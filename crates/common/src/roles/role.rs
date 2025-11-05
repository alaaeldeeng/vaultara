use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{prelude::Versioned, roles::role_scope::RoleScope};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub scope: RoleScope,
    pub client_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub is_composite: bool,
    pub versioning: Versioned,
}
