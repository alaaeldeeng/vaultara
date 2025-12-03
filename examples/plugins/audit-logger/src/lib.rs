//! Audit Logger Plugin for Vaultara
//!
//! This plugin demonstrates how to create an audit logging plugin that
//! captures all authentication and authorization events for compliance
//! and security monitoring.
//!
//! The plugin supports sending audit logs to:
//! - External HTTP endpoints (SIEM, log aggregators)
//! - File-based logging
//! - Standard output (for container environments)
//!
//! # Configuration
//!
//! ```json
//! {
//!     "webhook_url": "https://siem.example.com/api/logs",
//!     "webhook_headers": {
//!         "Authorization": "Bearer token123"
//!     },
//!     "log_file": "/var/log/vaultara/audit.json",
//!     "log_to_stdout": true,
//!     "include_ip": true,
//!     "include_user_agent": true,
//!     "events": ["auth", "session", "access"]
//! }
//! ```

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use vaultara_plugin_sdk::prelude::*;
use vaultara_plugin_sdk::vaultara_plugin;

/// Configuration for the audit logger plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditConfig {
    /// Webhook URL to send audit events
    #[serde(default)]
    pub webhook_url: Option<String>,
    
    /// Custom headers for webhook requests
    #[serde(default)]
    pub webhook_headers: std::collections::HashMap<String, String>,
    
    /// Path to log file
    #[serde(default)]
    pub log_file: Option<String>,
    
    /// Whether to log to stdout
    #[serde(default)]
    pub log_to_stdout: bool,
    
    /// Include IP address in logs
    #[serde(default = "default_true")]
    pub include_ip: bool,
    
    /// Include user agent in logs
    #[serde(default = "default_true")]
    pub include_user_agent: bool,
    
    /// Event categories to log
    #[serde(default = "default_events")]
    pub events: Vec<String>,
}

fn default_true() -> bool { true }

fn default_events() -> Vec<String> {
    vec!["auth".to_string(), "session".to_string(), "access".to_string(), "user".to_string()]
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            webhook_url: None,
            webhook_headers: std::collections::HashMap::new(),
            log_file: None,
            log_to_stdout: true,
            include_ip: true,
            include_user_agent: true,
            events: default_events(),
        }
    }
}

/// Audit log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    /// Unique ID for this audit entry
    pub id: Uuid,
    
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    
    /// Event type/hook name
    pub event: String,
    
    /// Event category (auth, session, access, user)
    pub category: String,
    
    /// Tenant ID
    pub tenant_id: Uuid,
    
    /// User ID (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    
    /// Session ID (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<Uuid>,
    
    /// IP address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    
    /// User agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    
    /// Event outcome (success, failure, pending)
    pub outcome: String,
    
    /// Additional event data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// Audit logger plugin
pub struct AuditLoggerPlugin {
    config: Option<AuditConfig>,
    initialized: bool,
}

impl Default for AuditLoggerPlugin {
    fn default() -> Self {
        Self {
            config: None,
            initialized: false,
        }
    }
}

impl AuditLoggerPlugin {
    /// Get the event category from hook name
    fn get_category(&self, hook: &str) -> String {
        match hook {
            h if h.contains("auth") => "auth".to_string(),
            h if h.contains("session") => "session".to_string(),
            h if h.contains("access") => "access".to_string(),
            h if h.contains("user") => "user".to_string(),
            h if h.contains("password") => "password".to_string(),
            h if h.contains("mfa") => "mfa".to_string(),
            h if h.contains("token") => "token".to_string(),
            _ => "other".to_string(),
        }
    }
    
    /// Check if this event should be logged
    fn should_log(&self, hook: &str) -> bool {
        let config = match &self.config {
            Some(c) => c,
            None => return false,
        };
        
        if config.events.is_empty() {
            return true;
        }
        
        let category = self.get_category(hook);
        config.events.iter().any(|e| e.eq_ignore_ascii_case(&category))
    }
    
    /// Create an audit entry from context
    fn create_entry(&self, hook: &str, context: &HookContext) -> AuditEntry {
        let config = self.config.as_ref().unwrap();
        
        AuditEntry {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            event: hook.to_string(),
            category: self.get_category(hook),
            tenant_id: context.tenant_id,
            user_id: context.user_id,
            session_id: context.session_id,
            ip_address: if config.include_ip { context.ip_address.clone() } else { None },
            user_agent: if config.include_user_agent { context.user_agent.clone() } else { None },
            outcome: self.determine_outcome(hook),
            details: if context.data.is_empty() {
                None
            } else {
                Some(serde_json::json!(context.data))
            },
        }
    }
    
    /// Determine outcome based on hook type
    fn determine_outcome(&self, hook: &str) -> String {
        match hook {
            h if h.starts_with("pre_") => "pending".to_string(),
            h if h.starts_with("post_") => "success".to_string(),
            h if h.contains("failed") => "failure".to_string(),
            _ => "unknown".to_string(),
        }
    }
    
    /// Log the audit entry
    fn log_entry(&self, entry: &AuditEntry) {
        let config = match &self.config {
            Some(c) => c,
            None => return,
        };
        
        let json = match serde_json::to_string(entry) {
            Ok(j) => j,
            Err(_) => return,
        };
        
        // Log to stdout
        if config.log_to_stdout {
            println!("{}", json);
        }
        
        // Log to file (simplified - in production would use proper file handling)
        if let Some(ref _path) = config.log_file {
            // In a real implementation, you would:
            // 1. Open/create the file
            // 2. Append the JSON line
            // 3. Handle rotation, etc.
            // For this example, we just log that we would write
            #[cfg(debug_assertions)]
            println!("[AUDIT] Would write to file: {}", json);
        }
        
        // Send to webhook (simplified - in production would use async HTTP)
        if let Some(ref _url) = config.webhook_url {
            // In a real implementation, you would:
            // 1. Make an HTTP POST request
            // 2. Include the configured headers
            // 3. Handle retries on failure
            // For this example, we just log that we would send
            #[cfg(debug_assertions)]
            println!("[AUDIT] Would send to webhook: {}", json);
        }
    }
}

impl VaultaraPlugin for AuditLoggerPlugin {
    const NAME: &'static str = "audit-logger";
    const VERSION: &'static str = "1.0.0";
    const DISPLAY_NAME: &'static str = "Audit Event Logger";

    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        self.config = Some(config.into_typed::<AuditConfig>()?);
        self.initialized = true;
        Ok(())
    }

    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
        if !self.initialized {
            return HookResult::continue_flow();
        }
        
        // Check if we should log this event
        if !self.should_log(hook) {
            return HookResult::continue_flow();
        }
        
        // Create and log the audit entry
        let entry = self.create_entry(hook, context);
        self.log_entry(&entry);
        
        // Audit logging is passive - always continue the flow
        HookResult::continue_flow()
    }

    fn shutdown(&mut self) -> Result<(), PluginError> {
        self.initialized = false;
        self.config = None;
        Ok(())
    }

    fn health_check(&self) -> bool {
        self.initialized
    }
}

// Register the plugin
vaultara_plugin!(AuditLoggerPlugin);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_context() -> HookContext {
        HookContext {
            tenant_id: Uuid::new_v4(),
            user_id: Some(Uuid::new_v4()),
            session_id: Some(Uuid::new_v4()),
            ip_address: Some("192.168.1.1".to_string()),
            user_agent: Some("TestAgent/1.0".to_string()),
            data: HashMap::new(),
            config: HashMap::new(),
        }
    }

    #[test]
    fn test_event_categorization() {
        let plugin = AuditLoggerPlugin::default();
        
        assert_eq!(plugin.get_category("pre_auth"), "auth");
        assert_eq!(plugin.get_category("post_session_create"), "session");
        assert_eq!(plugin.get_category("pre_access_check"), "access");
        assert_eq!(plugin.get_category("post_user_create"), "user");
    }

    #[test]
    fn test_outcome_determination() {
        let plugin = AuditLoggerPlugin::default();
        
        assert_eq!(plugin.determine_outcome("pre_auth"), "pending");
        assert_eq!(plugin.determine_outcome("post_auth"), "success");
        assert_eq!(plugin.determine_outcome("auth_failed"), "failure");
    }

    #[test]
    fn test_should_log_with_filter() {
        let mut plugin = AuditLoggerPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "events": ["auth", "session"],
                "log_to_stdout": false
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        assert!(plugin.should_log("pre_auth"));
        assert!(plugin.should_log("post_session_create"));
        assert!(!plugin.should_log("pre_access_check"));
    }

    #[test]
    fn test_audit_entry_creation() {
        let mut plugin = AuditLoggerPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "include_ip": true,
                "include_user_agent": true
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        let context = create_test_context();
        let entry = plugin.create_entry("pre_auth", &context);
        
        assert_eq!(entry.event, "pre_auth");
        assert_eq!(entry.category, "auth");
        assert_eq!(entry.outcome, "pending");
        assert!(entry.ip_address.is_some());
        assert!(entry.user_agent.is_some());
    }

    #[test]
    fn test_hook_execution_continues() {
        let mut plugin = AuditLoggerPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "log_to_stdout": false
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        let context = create_test_context();
        let result = plugin.execute_hook("pre_auth", &context);
        
        // Audit logger should never block the flow
        assert!(result.continue_processing);
        assert!(result.error.is_none());
    }
}
