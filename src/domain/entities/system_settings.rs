//! System settings entity

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// System settings entity
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, FromRow)]
pub struct SystemSettings {
    pub id: Uuid,

    // Setup status
    pub is_setup_complete: bool,
    pub setup_completed_at: Option<DateTime<Utc>>,
    pub setup_completed_by: Option<Uuid>,

    // Installation info
    pub installation_id: Uuid,
    pub installed_at: DateTime<Utc>,
    pub installed_version: String,

    // Current version
    pub current_version: String,
    pub last_updated_at: DateTime<Utc>,

    // Founder access
    #[serde(skip_serializing)]
    pub founder_secret_hash: Option<String>,
    pub founder_enabled: bool,

    // Settings
    pub settings: serde_json::Value,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// System settings configuration
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, Default)]
pub struct SystemSettingsConfig {
    pub allow_registration: bool,
    pub require_email_verification: bool,
    pub default_license_tier: String,
    pub session_lifetime_hours: i32,
    pub global_session_lifetime_hours: i32,
}

impl SystemSettings {
    /// Get parsed settings
    pub fn get_config(&self) -> SystemSettingsConfig {
        serde_json::from_value(self.settings.clone()).unwrap_or_default()
    }

    /// Check if setup is required
    pub fn requires_setup(&self) -> bool {
        !self.is_setup_complete
    }
}

/// Setup request for first-time configuration
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct SetupRequest {
    // Founder credentials (optional, for bypassing license)
    pub founder_secret: Option<String>,

    // Tenant configuration
    pub tenant_name: String,
    pub tenant_slug: String,
    pub tenant_display_name: Option<String>,

    // Admin user
    pub admin_email: String,
    pub admin_password: String,
    pub admin_first_name: Option<String>,
    pub admin_last_name: Option<String>,

    // License (required unless founder)
    pub license_key: Option<String>,

    // Optional settings
    pub settings: Option<SystemSettingsConfig>,
}

/// Setup response
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct SetupResponse {
    pub success: bool,
    pub tenant_id: Uuid,
    pub admin_user_id: Uuid,
    pub is_founder: bool,
    pub license_tier: String,
    pub message: String,
}

/// Setup status response
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct SetupStatusResponse {
    pub is_setup_complete: bool,
    pub installation_id: Uuid,
    pub installed_version: String,
    pub current_version: String,
}
