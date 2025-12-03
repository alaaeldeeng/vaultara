//! Plugin entity for extensibility system

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

/// Plugin type enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Type, PartialEq, Eq)]
#[sqlx(type_name = "plugin_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum PluginType {
    AuthHook,
    EventListener,
    IdentityProvider,
    PolicyEngine,
    Storage,
    Notification,
}

/// Plugin status enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Type, PartialEq, Eq)]
#[sqlx(type_name = "plugin_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum PluginStatus {
    Enabled,
    #[default]
    Disabled,
    Error,
    Installing,
    Uninstalling,
}

/// Plugin runtime enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Type, PartialEq, Eq)]
#[sqlx(type_name = "plugin_runtime", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum PluginRuntime {
    /// Native plugin (shared library loaded with libloading)
    #[default]
    Native,
    /// WebAssembly plugin (loaded with wasmtime)
    Wasm,
}

/// Plugin entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct Plugin {
    pub id: Uuid,

    /// Plugin identity
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub version: String,
    pub author: Option<String>,
    pub homepage_url: Option<String>,

    /// Plugin type and runtime
    pub plugin_type: PluginType,
    pub runtime: PluginRuntime,

    /// Configuration
    pub config_schema: serde_json::Value,
    pub default_config: serde_json::Value,

    /// Entry point
    pub entry_point: String,

    /// Required permissions
    pub required_permissions: Option<Vec<String>>,

    /// Status
    pub status: PluginStatus,
    pub error_message: Option<String>,

    /// Metrics
    pub invocation_count: i64,
    pub last_invoked_at: Option<DateTime<Utc>>,
    pub average_latency_ms: f64,

    /// Audit
    pub installed_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub installed_by: Option<Uuid>,
}

impl Plugin {
    /// Check if plugin is ready to be invoked
    pub fn is_ready(&self) -> bool {
        self.status == PluginStatus::Enabled
    }
}

/// Plugin instance (per-tenant configuration)
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct PluginInstance {
    pub id: Uuid,
    pub plugin_id: Uuid,
    pub tenant_id: Uuid,

    /// Configuration override
    pub config: serde_json::Value,

    /// Status
    pub is_enabled: bool,
    pub priority: i32,

    /// Audit
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

/// Plugin event record
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct PluginEvent {
    pub id: Uuid,
    pub plugin_id: Uuid,
    pub tenant_id: Option<Uuid>,

    /// Event details
    pub event_type: String,
    pub event_data: serde_json::Value,

    /// Execution info
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i32>,

    /// Result
    pub success: Option<bool>,
    pub error_message: Option<String>,
    pub result_data: serde_json::Value,

    pub created_at: DateTime<Utc>,
}

/// Plugin manifest for installation
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct PluginManifest {
    /// Plugin name (unique identifier)
    pub name: String,
    /// Display name
    pub display_name: String,
    /// Description
    pub description: Option<String>,
    /// Version (semver)
    pub version: String,
    /// Author
    pub author: Option<String>,
    /// Homepage URL
    pub homepage_url: Option<String>,
    /// Plugin type
    pub plugin_type: PluginType,
    /// Runtime
    pub runtime: PluginRuntime,
    /// Entry point (relative path)
    pub entry_point: String,
    /// Configuration schema (JSON Schema)
    pub config_schema: Option<serde_json::Value>,
    /// Default configuration
    pub default_config: Option<serde_json::Value>,
    /// Required permissions
    pub required_permissions: Vec<String>,
    /// Minimum Vaultara version
    pub min_vaultara_version: Option<String>,
}

/// Plugin hook context passed to plugins
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct PluginHookContext {
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Plugin configuration
    pub config: serde_json::Value,
    /// Hook type
    pub hook: String,
    /// Request data
    pub request: serde_json::Value,
    /// Metadata
    pub metadata: serde_json::Value,
}

/// Plugin hook result returned from plugins
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct PluginHookResult {
    /// Whether to continue processing
    pub continue_processing: bool,
    /// Modified request (if any)
    pub modified_request: Option<serde_json::Value>,
    /// Additional data to include
    pub extra_data: Option<serde_json::Value>,
    /// Error message (if failed)
    pub error: Option<String>,
}

impl Default for PluginHookResult {
    fn default() -> Self {
        Self {
            continue_processing: true,
            modified_request: None,
            extra_data: None,
            error: None,
        }
    }
}

/// Known plugin hooks
pub mod hooks {
    // Authentication hooks
    pub const PRE_AUTH: &str = "pre_auth";
    pub const POST_AUTH: &str = "post_auth";
    pub const PRE_TOKEN_ISSUE: &str = "pre_token_issue";
    pub const POST_TOKEN_ISSUE: &str = "post_token_issue";

    // User lifecycle hooks
    pub const PRE_USER_CREATE: &str = "pre_user_create";
    pub const POST_USER_CREATE: &str = "post_user_create";
    pub const PRE_USER_UPDATE: &str = "pre_user_update";
    pub const POST_USER_UPDATE: &str = "post_user_update";
    pub const PRE_USER_DELETE: &str = "pre_user_delete";
    pub const POST_USER_DELETE: &str = "post_user_delete";

    // Authorization hooks
    pub const PRE_ACCESS_CHECK: &str = "pre_access_check";
    pub const POST_ACCESS_CHECK: &str = "post_access_check";

    // Session hooks
    pub const PRE_SESSION_CREATE: &str = "pre_session_create";
    pub const POST_SESSION_CREATE: &str = "post_session_create";
    pub const PRE_SESSION_END: &str = "pre_session_end";
    pub const POST_SESSION_END: &str = "post_session_end";
}
