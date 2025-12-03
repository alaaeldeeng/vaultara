//! Plugin types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Plugin metadata information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    /// Plugin name (unique identifier)
    pub name: String,
    /// Plugin version (semver)
    pub version: String,
    /// Display name
    pub display_name: String,
    /// Description
    pub description: String,
    /// Author
    pub author: String,
    /// Plugin type
    pub plugin_type: PluginType,
    /// Supported hooks
    pub hooks: Vec<HookType>,
    /// Required configuration keys
    pub config_schema: Vec<ConfigField>,
}

/// Plugin type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginType {
    /// Authentication provider (MFA, passwordless, etc.)
    Authentication,
    /// Notification provider (SMS, push, etc.)
    Notification,
    /// Resource provider (custom resources)
    Resource,
    /// Hook handler (lifecycle events)
    Hook,
    /// Full extension (multiple capabilities)
    Extension,
}

/// Hook type for plugin events
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookType {
    /// Before authentication
    PreAuthentication,
    /// After successful authentication
    PostAuthentication,
    /// After failed authentication
    PostAuthenticationFailed,
    /// Before authorization check
    PreAuthorization,
    /// After authorization check
    PostAuthorization,
    /// Before user creation
    PreUserCreate,
    /// After user creation
    PostUserCreate,
    /// Before user update
    PreUserUpdate,
    /// After user update
    PostUserUpdate,
    /// Before user deletion
    PreUserDelete,
    /// After user deletion
    PostUserDelete,
    /// Session created
    SessionCreated,
    /// Session terminated
    SessionTerminated,
    /// Password changed
    PasswordChanged,
    /// MFA enrolled
    MfaEnrolled,
    /// MFA verified
    MfaVerified,
}

/// Configuration field schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigField {
    /// Field name
    pub name: String,
    /// Display label
    pub label: String,
    /// Field type
    pub field_type: ConfigFieldType,
    /// Is required
    pub required: bool,
    /// Default value
    pub default: Option<serde_json::Value>,
    /// Description/help text
    pub description: Option<String>,
    /// Validation pattern (regex)
    pub pattern: Option<String>,
}

/// Configuration field type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldType {
    String,
    Number,
    Boolean,
    Secret,
    Url,
    Email,
    Select,
    MultiSelect,
}

/// Plugin context for hook execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginContext {
    /// Tenant ID
    pub tenant_id: Uuid,
    /// User ID (if applicable)
    pub user_id: Option<Uuid>,
    /// Session ID (if applicable)
    pub session_id: Option<Uuid>,
    /// Request IP address
    pub ip_address: Option<String>,
    /// User agent
    pub user_agent: Option<String>,
    /// Additional context data
    pub data: HashMap<String, serde_json::Value>,
}

impl PluginContext {
    /// Create a new context
    pub fn new(tenant_id: Uuid) -> Self {
        Self {
            tenant_id,
            user_id: None,
            session_id: None,
            ip_address: None,
            user_agent: None,
            data: HashMap::new(),
        }
    }

    /// Set user ID
    pub fn with_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    /// Set session ID
    pub fn with_session(mut self, session_id: Uuid) -> Self {
        self.session_id = Some(session_id);
        self
    }

    /// Add context data
    pub fn with_data(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.data.insert(key.into(), value);
        self
    }
}
