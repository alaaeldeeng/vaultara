//! Permission entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Permission entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct Permission {
    pub id: Uuid,
    pub tenant_id: Uuid,

    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,

    // Resource and action
    pub resource: String,
    pub action: String,

    // Conditions for ABAC
    pub conditions: serde_json::Value,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl Permission {
    /// Check if the permission is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Get the permission identifier (resource:action)
    pub fn identifier(&self) -> String {
        format!("{}:{}", self.resource, self.action)
    }
}
