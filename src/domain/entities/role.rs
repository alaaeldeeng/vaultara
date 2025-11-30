//! Role entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Role entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct Role {
    pub id: Uuid,
    pub tenant_id: Uuid,

    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,

    // System role flag
    pub is_system: bool,

    // Composite roles
    pub is_composite: bool,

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

impl Role {
    /// Check if the role is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
