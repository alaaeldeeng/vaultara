//! Group entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Group entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct Group {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub parent_id: Option<Uuid>,

    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,

    // Hierarchical path
    pub path: String,

    // Metadata
    pub metadata: serde_json::Value,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl Group {
    /// Check if the group is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Check if this is a root group
    pub fn is_root(&self) -> bool {
        self.parent_id.is_none()
    }
}
