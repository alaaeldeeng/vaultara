use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleHierarchy {
    pub parent_role_id: Uuid,
    pub child_role_id: Uuid,
}
