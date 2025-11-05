
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{prelude::Versioned, role::role_scope::RoleScope};

pub mod role_scope;
pub mod role_hierarchy;
pub mod user_role;
pub mod group_role;
pub mod resource;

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
