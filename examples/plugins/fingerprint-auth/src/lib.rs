//! Fingerprint Authentication Plugin for Vaultara
//!
//! This plugin demonstrates how to create a biometric authentication provider
//! that integrates with fingerprint readers for hardware-based MFA.
//!
//! # Use Cases
//!
//! - Physical access control systems
//! - High-security environments requiring biometric MFA
//! - Passwordless authentication via fingerprint
//! - Second factor authentication
//!
//! # Configuration
//!
//! ```json
//! {
//!     "api_endpoint": "http://localhost:9090",
//!     "api_key": "your-fingerprint-server-api-key",
//!     "match_threshold": 80,
//!     "max_attempts": 3,
//!     "enrollment_captures": 3,
//!     "timeout_seconds": 60
//! }
//! ```
//!
//! # Building
//!
//! ```bash
//! cargo build --release
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::RwLock;
use vaultara_plugin_sdk::prelude::*;
use vaultara_plugin_sdk::vaultara_plugin;

/// Configuration for the fingerprint authentication plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintConfig {
    /// API endpoint for the fingerprint matching service
    pub api_endpoint: String,

    /// API key for authentication
    pub api_key: String,

    /// Minimum match score (0-100) to consider a match
    #[serde(default = "default_match_threshold")]
    pub match_threshold: u8,

    /// Maximum scan attempts before temporary lockout
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u8,

    /// Number of captures needed during enrollment
    #[serde(default = "default_enrollment_captures")]
    pub enrollment_captures: u8,

    /// Timeout for fingerprint capture in seconds
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u32,
}

fn default_match_threshold() -> u8 {
    80
}
fn default_max_attempts() -> u8 {
    3
}
fn default_enrollment_captures() -> u8 {
    3
}
fn default_timeout() -> u32 {
    60
}

impl Default for FingerprintConfig {
    fn default() -> Self {
        Self {
            api_endpoint: "http://localhost:9090".to_string(),
            api_key: String::new(),
            match_threshold: default_match_threshold(),
            max_attempts: default_max_attempts(),
            enrollment_captures: default_enrollment_captures(),
            timeout_seconds: default_timeout(),
        }
    }
}

/// Stored fingerprint data for a user
#[derive(Debug, Clone, Serialize, Deserialize)]
struct UserFingerprint {
    templates: Vec<String>,          // Base64-encoded fingerprint templates
    enrolled_at: chrono::DateTime<chrono::Utc>,
    last_used: Option<chrono::DateTime<chrono::Utc>>,
    device_name: Option<String>,
}

/// In-memory fingerprint storage (in production, use a secure database)
struct FingerprintStore {
    users: HashMap<uuid::Uuid, UserFingerprint>,
    pending_enrollments: HashMap<String, uuid::Uuid>, // challenge_id -> user_id
    failed_attempts: HashMap<uuid::Uuid, (u8, chrono::DateTime<chrono::Utc>)>,
}

/// Fingerprint authentication plugin
pub struct FingerprintAuthPlugin {
    config: Option<FingerprintConfig>,
    store: RwLock<FingerprintStore>,
    initialized: bool,
}

impl Default for FingerprintAuthPlugin {
    fn default() -> Self {
        Self {
            config: None,
            store: RwLock::new(FingerprintStore {
                users: HashMap::new(),
                pending_enrollments: HashMap::new(),
                failed_attempts: HashMap::new(),
            }),
            initialized: false,
        }
    }
}

impl FingerprintAuthPlugin {
    /// Check if a user is temporarily locked out due to failed attempts
    fn is_locked_out(&self, user_id: &uuid::Uuid) -> bool {
        let config = match &self.config {
            Some(c) => c,
            None => return false,
        };

        let store = match self.store.read() {
            Ok(s) => s,
            Err(_) => return false,
        };

        if let Some((attempts, last_attempt)) = store.failed_attempts.get(user_id) {
            if *attempts >= config.max_attempts {
                // Lockout for 15 minutes after max attempts
                let lockout_duration = chrono::Duration::minutes(15);
                if chrono::Utc::now() - *last_attempt < lockout_duration {
                    return true;
                }
            }
        }
        false
    }

    /// Record a failed authentication attempt
    fn record_failed_attempt(&self, user_id: &uuid::Uuid) {
        if let Ok(mut store) = self.store.write() {
            let now = chrono::Utc::now();
            let entry = store.failed_attempts.entry(*user_id).or_insert((0, now));
            entry.0 += 1;
            entry.1 = now;
        }
    }

    /// Clear failed attempts after successful auth
    fn clear_failed_attempts(&self, user_id: &uuid::Uuid) {
        if let Ok(mut store) = self.store.write() {
            store.failed_attempts.remove(user_id);
        }
    }

    /// Simulate fingerprint matching (in production, call external service)
    fn verify_fingerprint(&self, user_id: &uuid::Uuid, scan: &str) -> Result<u8, String> {
        let config = match &self.config {
            Some(c) => c,
            None => return Err("Plugin not configured".to_string()),
        };

        let store = self.store.read().map_err(|_| "Failed to acquire lock")?;

        let user_data = store
            .users
            .get(user_id)
            .ok_or("User not enrolled for fingerprint auth")?;

        // Simulate comparison - in production, call the fingerprint API
        // This example just checks if the scan matches any stored template
        for template in &user_data.templates {
            if template == scan {
                return Ok(100); // Perfect match
            }
            // Simulate partial matching
            if template.len() == scan.len() {
                let similarity = template
                    .chars()
                    .zip(scan.chars())
                    .filter(|(a, b)| a == b)
                    .count();
                let score = (similarity * 100 / template.len().max(1)) as u8;
                if score >= config.match_threshold {
                    return Ok(score);
                }
            }
        }

        Ok(0) // No match
    }

    /// Handle enrollment start
    fn handle_enrollment_start(&self, context: &HookContext) -> HookResult {
        let user_id = match context.user_id {
            Some(id) => id,
            None => return HookResult::error("User ID required for enrollment"),
        };

        // Check enrollment type
        let mfa_type = context.get_string("mfa_type").unwrap_or("");
        if mfa_type != "fingerprint" && mfa_type != "biometric" {
            return HookResult::continue_flow(); // Not our enrollment type
        }

        // Generate challenge
        let challenge_id = uuid::Uuid::new_v4().to_string();

        if let Ok(mut store) = self.store.write() {
            store.pending_enrollments.insert(challenge_id.clone(), user_id);
        }

        let config = self.config.as_ref().unwrap();

        HookResult::continue_flow().with_extra(serde_json::json!({
            "challenge_id": challenge_id,
            "instructions": "Place your finger on the reader",
            "capture_count": config.enrollment_captures,
            "timeout_seconds": config.timeout_seconds,
            "provider": "fingerprint"
        }))
    }

    /// Handle enrollment verification
    fn handle_enrollment_verify(&self, context: &HookContext) -> HookResult {
        let challenge_id = match context.get_string("challenge_id") {
            Some(id) => id.to_string(),
            None => return HookResult::continue_flow(), // Not our challenge
        };

        let template = match context.get_string("template") {
            Some(t) => t.to_string(),
            None => {
                return HookResult::error("Fingerprint template required");
            }
        };

        // Get user from pending enrollment
        let user_id = {
            let store = match self.store.read() {
                Ok(s) => s,
                Err(_) => return HookResult::error("Failed to read store"),
            };
            match store.pending_enrollments.get(&challenge_id) {
                Some(id) => *id,
                None => return HookResult::continue_flow(), // Not our challenge
            }
        };

        // Store the fingerprint template
        if let Ok(mut store) = self.store.write() {
            store.pending_enrollments.remove(&challenge_id);

            let entry = store.users.entry(user_id).or_insert(UserFingerprint {
                templates: Vec::new(),
                enrolled_at: chrono::Utc::now(),
                last_used: None,
                device_name: context.get_string("device_name").map(|s| s.to_string()),
            });

            entry.templates.push(template);
        }

        HookResult::continue_flow().with_extra(serde_json::json!({
            "enrolled": true,
            "provider": "fingerprint"
        }))
    }

    /// Handle authentication
    fn handle_authentication(&self, context: &HookContext) -> HookResult {
        // Check if fingerprint auth is requested
        let auth_method = context.get_string("auth_method").unwrap_or("");
        let mfa_type = context.get_string("mfa_type").unwrap_or("");

        if auth_method != "fingerprint" && mfa_type != "fingerprint" {
            return HookResult::continue_flow(); // Not our auth method
        }

        let user_id = match context.user_id {
            Some(id) => id,
            None => return HookResult::error("User ID required for fingerprint auth"),
        };

        // Check lockout
        if self.is_locked_out(&user_id) {
            return HookResult::stop("Too many failed attempts. Please try again later.");
        }

        let scan = match context.get_string("fingerprint_scan") {
            Some(s) => s.to_string(),
            None => return HookResult::error("Fingerprint scan required"),
        };

        let config = self.config.as_ref().unwrap();

        match self.verify_fingerprint(&user_id, &scan) {
            Ok(score) => {
                if score >= config.match_threshold {
                    self.clear_failed_attempts(&user_id);

                    // Update last used timestamp
                    if let Ok(mut store) = self.store.write() {
                        if let Some(data) = store.users.get_mut(&user_id) {
                            data.last_used = Some(chrono::Utc::now());
                        }
                    }

                    HookResult::continue_flow().with_extra(serde_json::json!({
                        "fingerprint_verified": true,
                        "match_score": score,
                        "auth_method": "fingerprint"
                    }))
                } else {
                    self.record_failed_attempt(&user_id);
                    HookResult::stop("Fingerprint does not match")
                }
            }
            Err(e) => HookResult::error(format!("Fingerprint verification failed: {}", e)),
        }
    }

    /// Check if user has enrolled fingerprint
    fn handle_mfa_status(&self, context: &HookContext) -> HookResult {
        let user_id = match context.user_id {
            Some(id) => id,
            None => return HookResult::continue_flow(),
        };

        let enrolled = {
            let store = match self.store.read() {
                Ok(s) => s,
                Err(_) => return HookResult::continue_flow(),
            };
            store
                .users
                .get(&user_id)
                .map(|u| !u.templates.is_empty())
                .unwrap_or(false)
        };

        if enrolled {
            HookResult::continue_flow().with_extra(serde_json::json!({
                "fingerprint_enrolled": true,
                "available_methods": ["fingerprint"]
            }))
        } else {
            HookResult::continue_flow()
        }
    }
}

impl VaultaraPlugin for FingerprintAuthPlugin {
    const NAME: &'static str = "fingerprint-auth";
    const VERSION: &'static str = "1.0.0";
    const DISPLAY_NAME: &'static str = "Fingerprint Biometric Authentication";

    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        let fp_config: FingerprintConfig = config.into_typed()?;

        // Validate required fields
        if fp_config.api_key.is_empty() {
            return Err(PluginError::Configuration("api_key is required".to_string()));
        }

        self.config = Some(fp_config);
        self.initialized = true;
        Ok(())
    }

    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
        if !self.initialized {
            return HookResult::error("Plugin not initialized");
        }

        match hook {
            // Handle MFA enrollment start
            hooks::PRE_MFA_ENROLLMENT => self.handle_enrollment_start(context),

            // Handle enrollment verification
            hooks::POST_MFA_ENROLLMENT => self.handle_enrollment_verify(context),

            // Handle authentication
            hooks::PRE_AUTH | hooks::PRE_MFA_VERIFY => self.handle_authentication(context),

            // Handle MFA status check
            hooks::PRE_SESSION_CREATE => self.handle_mfa_status(context),

            // For other hooks, just continue
            _ => HookResult::continue_flow(),
        }
    }

    fn shutdown(&mut self) -> Result<(), PluginError> {
        self.initialized = false;
        self.config = None;
        // Note: in production, persist enrolled fingerprints to a database
        Ok(())
    }

    fn health_check(&self) -> bool {
        self.initialized && self.config.is_some()
    }
}

// Register the plugin
vaultara_plugin!(FingerprintAuthPlugin);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_config() -> PluginConfig {
        PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "api_endpoint": "http://localhost:9090",
                "api_key": "test-api-key",
                "match_threshold": 80
            }))
            .unwrap(),
        )
    }

    #[test]
    fn test_plugin_init() {
        let mut plugin = FingerprintAuthPlugin::default();
        let result = plugin.init(create_test_config());
        assert!(result.is_ok());
        assert!(plugin.initialized);
        assert!(plugin.health_check());
    }

    #[test]
    fn test_enrollment_start() {
        let mut plugin = FingerprintAuthPlugin::default();
        plugin.init(create_test_config()).unwrap();

        let mut data = HashMap::new();
        data.insert("mfa_type".to_string(), serde_json::json!("fingerprint"));

        let context = HookContext {
            tenant_id: uuid::Uuid::new_v4(),
            user_id: Some(uuid::Uuid::new_v4()),
            session_id: None,
            ip_address: None,
            user_agent: None,
            data,
            config: HashMap::new(),
        };

        let result = plugin.execute_hook(hooks::PRE_MFA_ENROLLMENT, &context);
        assert!(result.continue_processing);
        assert!(result.extra_data.is_some());

        let extra = result.extra_data.unwrap();
        assert!(extra.get("challenge_id").is_some());
    }

    #[test]
    fn test_lockout_after_max_attempts() {
        let mut plugin = FingerprintAuthPlugin::default();
        plugin.init(create_test_config()).unwrap();

        let user_id = uuid::Uuid::new_v4();

        // Record max attempts
        for _ in 0..3 {
            plugin.record_failed_attempt(&user_id);
        }

        assert!(plugin.is_locked_out(&user_id));
    }

    #[test]
    fn test_clear_failed_attempts() {
        let mut plugin = FingerprintAuthPlugin::default();
        plugin.init(create_test_config()).unwrap();

        let user_id = uuid::Uuid::new_v4();

        plugin.record_failed_attempt(&user_id);
        plugin.record_failed_attempt(&user_id);
        plugin.clear_failed_attempts(&user_id);

        assert!(!plugin.is_locked_out(&user_id));
    }

    #[test]
    fn test_verify_fingerprint_not_enrolled() {
        let mut plugin = FingerprintAuthPlugin::default();
        plugin.init(create_test_config()).unwrap();

        let user_id = uuid::Uuid::new_v4();
        let result = plugin.verify_fingerprint(&user_id, "some-scan-data");
        assert!(result.is_err());
    }

    #[test]
    fn test_shutdown() {
        let mut plugin = FingerprintAuthPlugin::default();
        plugin.init(create_test_config()).unwrap();
        assert!(plugin.health_check());

        plugin.shutdown().unwrap();
        assert!(!plugin.health_check());
    }
}
