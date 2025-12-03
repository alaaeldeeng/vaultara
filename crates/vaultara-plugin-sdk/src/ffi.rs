//! FFI types and traits for plugin integration
//!
//! This module defines the core traits and types needed for plugins to work
//! with both native (libloading) and WASM (wasmtime) runtimes.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::PluginError;

/// Core trait that all Vaultara plugins must implement
///
/// This trait is used by the `vaultara_plugin!` macro to generate
/// the necessary FFI exports.
///
/// # Example
///
/// ```rust,ignore
/// use vaultara_plugin_sdk::prelude::*;
///
/// struct MyPlugin {
///     api_key: Option<String>,
/// }
///
/// impl Default for MyPlugin {
///     fn default() -> Self {
///         Self { api_key: None }
///     }
/// }
///
/// impl VaultaraPlugin for MyPlugin {
///     const NAME: &'static str = "my-plugin";
///     const VERSION: &'static str = "1.0.0";
///     const DISPLAY_NAME: &'static str = "My Custom Plugin";
///
///     fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
///         self.api_key = config.get_string("api_key");
///         Ok(())
///     }
///
///     fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
///         match hook {
///             "pre_auth" => {
///                 // Custom pre-authentication logic
///                 HookResult::continue_flow()
///             }
///             _ => HookResult::continue_flow(),
///         }
///     }
/// }
/// ```
pub trait VaultaraPlugin: Default + Send + Sync {
    /// Plugin name (unique identifier)
    const NAME: &'static str;

    /// Plugin version (semver)
    const VERSION: &'static str;

    /// Display name for UI
    const DISPLAY_NAME: &'static str;

    /// Initialize the plugin with configuration
    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError>;

    /// Execute a hook
    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult;

    /// Shutdown the plugin (optional)
    fn shutdown(&mut self) -> Result<(), PluginError> {
        Ok(())
    }

    /// Health check (optional)
    fn health_check(&self) -> bool {
        true
    }
}

/// Plugin configuration passed during initialization
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginConfig {
    /// Configuration values as key-value pairs
    #[serde(flatten)]
    pub values: HashMap<String, serde_json::Value>,
}

impl PluginConfig {
    /// Create a new empty config
    pub fn new() -> Self {
        Self::default()
    }

    /// Create config from a HashMap
    pub fn from_map(values: HashMap<String, serde_json::Value>) -> Self {
        Self { values }
    }

    /// Get a string value
    pub fn get_string(&self, key: &str) -> Option<String> {
        self.values.get(key)?.as_str().map(String::from)
    }

    /// Get a boolean value
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.values.get(key)?.as_bool()
    }

    /// Get an integer value
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.values.get(key)?.as_i64()
    }

    /// Get a float value
    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.values.get(key)?.as_f64()
    }

    /// Get an array value
    pub fn get_array(&self, key: &str) -> Option<&Vec<serde_json::Value>> {
        self.values.get(key)?.as_array()
    }

    /// Get an object value
    pub fn get_object(&self, key: &str) -> Option<&serde_json::Map<String, serde_json::Value>> {
        self.values.get(key)?.as_object()
    }

    /// Get a required string value (returns error if missing)
    pub fn require_string(&self, key: &str) -> Result<String, PluginError> {
        self.get_string(key)
            .ok_or_else(|| PluginError::Configuration(format!("Missing required config: {}", key)))
    }

    /// Get a required integer value
    pub fn require_i64(&self, key: &str) -> Result<i64, PluginError> {
        self.get_i64(key)
            .ok_or_else(|| PluginError::Configuration(format!("Missing required config: {}", key)))
    }

    /// Check if a key exists
    pub fn contains(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    /// Deserialize into a typed config struct
    pub fn into_typed<T: for<'de> Deserialize<'de>>(self) -> Result<T, PluginError> {
        serde_json::from_value(serde_json::Value::Object(self.values.into_iter().collect()))
            .map_err(|e| PluginError::Configuration(e.to_string()))
    }
}

/// Hook execution context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookContext {
    /// Tenant ID
    pub tenant_id: Uuid,

    /// User ID (if applicable)
    #[serde(default)]
    pub user_id: Option<Uuid>,

    /// Session ID (if applicable)
    #[serde(default)]
    pub session_id: Option<Uuid>,

    /// Request IP address
    #[serde(default)]
    pub ip_address: Option<String>,

    /// User agent
    #[serde(default)]
    pub user_agent: Option<String>,

    /// Hook-specific data
    #[serde(default)]
    pub data: HashMap<String, serde_json::Value>,

    /// Plugin configuration (merged with tenant config)
    #[serde(default)]
    pub config: HashMap<String, serde_json::Value>,
}

impl HookContext {
    /// Get a string from the context data
    pub fn get_string(&self, key: &str) -> Option<String> {
        self.data.get(key)?.as_str().map(String::from)
    }

    /// Get a boolean from the context data
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.data.get(key)?.as_bool()
    }

    /// Get an integer from the context data
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.data.get(key)?.as_i64()
    }

    /// Get a config value
    pub fn get_config(&self, key: &str) -> Option<&serde_json::Value> {
        self.config.get(key)
    }

    /// Get a config string
    pub fn get_config_string(&self, key: &str) -> Option<String> {
        self.config.get(key)?.as_str().map(String::from)
    }
}

/// Result of hook execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookResult {
    /// Whether to continue processing the request
    pub continue_processing: bool,

    /// Modified request data (if any changes needed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified_request: Option<serde_json::Value>,

    /// Additional data to include in the response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_data: Option<serde_json::Value>,

    /// Error message (if hook failed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Default for HookResult {
    fn default() -> Self {
        Self::continue_flow()
    }
}

impl HookResult {
    /// Continue processing the request
    pub fn continue_flow() -> Self {
        Self {
            continue_processing: true,
            modified_request: None,
            extra_data: None,
            error: None,
        }
    }

    /// Stop processing with an error
    pub fn stop(reason: impl Into<String>) -> Self {
        Self {
            continue_processing: false,
            modified_request: None,
            extra_data: None,
            error: Some(reason.into()),
        }
    }

    /// Stop processing with an error (alias)
    pub fn error(message: impl Into<String>) -> Self {
        Self::stop(message)
    }

    /// Continue with modified data
    pub fn continue_with_data(data: serde_json::Value) -> Self {
        Self {
            continue_processing: true,
            modified_request: Some(data),
            extra_data: None,
            error: None,
        }
    }

    /// Add extra data to the response
    pub fn with_extra(mut self, data: serde_json::Value) -> Self {
        self.extra_data = Some(data);
        self
    }

    /// Modify the request data
    pub fn with_modified_request(mut self, data: serde_json::Value) -> Self {
        self.modified_request = Some(data);
        self
    }
}

/// Known hook names
pub mod hooks {
    // Authentication hooks
    pub const PRE_AUTH: &str = "pre_auth";
    pub const POST_AUTH: &str = "post_auth";
    pub const AUTH_FAILED: &str = "auth_failed";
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

    // MFA hooks
    pub const PRE_MFA_VERIFY: &str = "pre_mfa_verify";
    pub const POST_MFA_VERIFY: &str = "post_mfa_verify";
    pub const MFA_CHALLENGE: &str = "mfa_challenge";

    // Password hooks
    pub const PRE_PASSWORD_CHANGE: &str = "pre_password_change";
    pub const POST_PASSWORD_CHANGE: &str = "post_password_change";
    pub const PASSWORD_RESET_REQUEST: &str = "password_reset_request";
}
