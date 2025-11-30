//! Tenant entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Tenant/Realm entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct Tenant {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub display_name: Option<String>,
    pub description: Option<String>,

    // Branding
    pub logo_url: Option<String>,
    pub primary_color: Option<String>,

    // Settings
    pub settings: serde_json::Value,

    // Token configuration
    pub access_token_lifetime_seconds: i32,
    pub refresh_token_lifetime_seconds: i32,
    pub id_token_lifetime_seconds: i32,
    pub authorization_code_lifetime_seconds: i32,

    // Security settings
    pub password_policy: serde_json::Value,
    pub mfa_enabled: bool,
    pub mfa_required: bool,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl Tenant {
    /// Check if the tenant is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
