//! Hook handlers for lifecycle events

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{HookType, PluginConfig, PluginContext, PluginResult};

/// Hook execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookResult {
    /// Whether to continue the flow
    pub continue_flow: bool,
    /// Modified context data
    pub modified_data: HashMap<String, serde_json::Value>,
    /// Error message if flow should be stopped
    pub error: Option<String>,
    /// Redirect URL (for UI flows)
    pub redirect: Option<String>,
}

impl HookResult {
    /// Continue the flow
    pub fn continue_flow() -> Self {
        Self {
            continue_flow: true,
            modified_data: HashMap::new(),
            error: None,
            redirect: None,
        }
    }

    /// Stop the flow with an error
    pub fn stop(error: impl Into<String>) -> Self {
        Self {
            continue_flow: false,
            modified_data: HashMap::new(),
            error: Some(error.into()),
            redirect: None,
        }
    }

    /// Redirect to a URL
    pub fn redirect(url: impl Into<String>) -> Self {
        Self {
            continue_flow: false,
            modified_data: HashMap::new(),
            error: None,
            redirect: Some(url.into()),
        }
    }

    /// Add modified data
    pub fn with_data(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.modified_data.insert(key.into(), value);
        self
    }
}

/// Hook event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookEvent {
    /// Hook type
    pub hook_type: HookType,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// User ID (if applicable)
    pub user_id: Option<Uuid>,
    /// Session ID (if applicable)
    pub session_id: Option<Uuid>,
    /// Event timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Event data
    pub data: HashMap<String, serde_json::Value>,
    /// Context
    pub context: PluginContext,
}

impl HookEvent {
    /// Create a new hook event
    pub fn new(hook_type: HookType, context: PluginContext) -> Self {
        Self {
            hook_type,
            tenant_id: context.tenant_id,
            user_id: context.user_id,
            session_id: context.session_id,
            timestamp: chrono::Utc::now(),
            data: HashMap::new(),
            context,
        }
    }

    /// Add event data
    pub fn with_data(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.data.insert(key.into(), value);
        self
    }
}

/// Hook handler trait
pub trait HookHandler: Send + Sync {
    /// Handler name
    fn name(&self) -> &str;

    /// Supported hooks
    fn supported_hooks(&self) -> Vec<HookType>;

    /// Initialize the handler
    fn initialize(&mut self, config: PluginConfig) -> PluginResult<()>;

    /// Execute the hook
    async fn execute(&self, event: HookEvent) -> PluginResult<HookResult>;

    /// Priority (lower = executes first)
    fn priority(&self) -> i32 {
        100
    }
}

/// Pre-authentication hook
pub trait PreAuthenticationHook: HookHandler {
    /// Check if authentication should proceed
    async fn should_authenticate(&self, _event: &HookEvent) -> PluginResult<bool> {
        Ok(true)
    }

    /// Modify authentication request
    async fn modify_request(
        &self,
        _event: &HookEvent,
    ) -> PluginResult<HashMap<String, serde_json::Value>> {
        Ok(HashMap::new())
    }
}

/// Post-authentication hook
pub trait PostAuthenticationHook: HookHandler {
    /// Called after successful authentication
    async fn on_success(&self, event: &HookEvent) -> PluginResult<HookResult>;

    /// Called after failed authentication
    async fn on_failure(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }
}

/// User lifecycle hook
pub trait UserLifecycleHook: HookHandler {
    /// Called before user creation
    async fn before_create(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }

    /// Called after user creation
    async fn after_create(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }

    /// Called before user update
    async fn before_update(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }

    /// Called after user update
    async fn after_update(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }

    /// Called before user deletion
    async fn before_delete(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }

    /// Called after user deletion
    async fn after_delete(&self, _event: &HookEvent) -> PluginResult<HookResult> {
        Ok(HookResult::continue_flow())
    }
}
