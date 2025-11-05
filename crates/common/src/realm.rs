use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::prelude::Status;
use crate::prelude::Versioned;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Realm {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub key: String,
    pub name: String,
    pub is_default: bool,
    pub status: Status,
    pub versioning: Versioned,
}
