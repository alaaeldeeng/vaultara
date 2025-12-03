//! SMS Provider Plugin for Vaultara
//!
//! This plugin demonstrates how to create a native SMS notification provider
//! that can be used for OTP delivery, password resets, and other notifications.
//!
//! # Configuration
//!
//! ```json
//! {
//!     "api_key": "your-twilio-api-key",
//!     "api_url": "https://api.twilio.com/2010-04-01",
//!     "sender_id": "+15551234567",
//!     "default_country_code": "+1"
//! }
//! ```
//!
//! # Building
//!
//! ```bash
//! cargo build --release
//! ```
//!
//! The compiled plugin will be at:
//! - Linux: `target/release/libvaultara_plugin_sms_provider.so`
//! - macOS: `target/release/libvaultara_plugin_sms_provider.dylib`
//! - Windows: `target/release/vaultara_plugin_sms_provider.dll`

use serde::{Deserialize, Serialize};
use vaultara_plugin_sdk::prelude::*;
use vaultara_plugin_sdk::vaultara_plugin;

/// Configuration for the SMS provider plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsConfig {
    /// API key for the SMS service (e.g., Twilio Auth Token)
    pub api_key: String,

    /// API endpoint URL
    #[serde(default = "default_api_url")]
    pub api_url: String,

    /// Sender ID or phone number
    pub sender_id: String,

    /// Default country code for phone numbers
    #[serde(default = "default_country_code")]
    pub default_country_code: String,

    /// Account SID (for Twilio)
    #[serde(default)]
    pub account_sid: Option<String>,

    /// Maximum retry attempts
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
}

fn default_api_url() -> String {
    "https://api.twilio.com/2010-04-01".to_string()
}

fn default_country_code() -> String {
    "+1".to_string()
}

fn default_max_retries() -> u32 {
    3
}

impl Default for SmsConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            api_url: default_api_url(),
            sender_id: String::new(),
            default_country_code: default_country_code(),
            account_sid: None,
            max_retries: default_max_retries(),
        }
    }
}

/// SMS Provider plugin
pub struct SmsProviderPlugin {
    config: Option<SmsConfig>,
    initialized: bool,
}

impl Default for SmsProviderPlugin {
    fn default() -> Self {
        Self {
            config: None,
            initialized: false,
        }
    }
}

impl SmsProviderPlugin {
    /// Format phone number with country code
    fn format_phone_number(&self, phone: &str) -> String {
        let config = match &self.config {
            Some(c) => c,
            None => return phone.to_string(),
        };

        // If phone already starts with +, return as-is
        if phone.starts_with('+') {
            return phone.to_string();
        }

        // Add country code
        format!("{}{}", config.default_country_code, phone)
    }

    /// Simulate sending an SMS (in production, would make HTTP request to Twilio)
    fn send_sms(&self, to: &str, message: &str) -> Result<String, String> {
        let config = match &self.config {
            Some(c) => c,
            None => return Err("Plugin not configured".to_string()),
        };

        let formatted_to = self.format_phone_number(to);

        // In production, you would make an HTTP request:
        // POST {api_url}/Accounts/{account_sid}/Messages.json
        // with form data: To, From, Body
        // authenticated with api_key

        // Log the simulated send
        eprintln!(
            "[SMS Plugin] Sending SMS from {} to {}: {}",
            config.sender_id, formatted_to, message
        );

        // Generate a mock message ID
        let message_id = format!("SM{}", uuid::Uuid::new_v4().to_string().replace('-', ""));
        Ok(message_id)
    }

    /// Handle notification hooks
    fn handle_notification(&self, context: &HookContext) -> HookResult {
        // Extract notification details from context
        let recipient = match context.get_string("recipient") {
            Some(r) => r,
            None => return HookResult::error("Missing recipient in context"),
        };

        let message = match context.get_string("message") {
            Some(m) => m,
            None => return HookResult::error("Missing message in context"),
        };

        // Check if this is an SMS notification
        let channel = context.get_string("channel").unwrap_or("sms");
        if channel != "sms" {
            // Not our channel, continue to next handler
            return HookResult::continue_flow();
        }

        // Send the SMS
        match self.send_sms(recipient, message) {
            Ok(message_id) => HookResult::continue_flow().with_extra(serde_json::json!({
                "message_id": message_id,
                "provider": "twilio",
                "status": "sent"
            })),
            Err(e) => HookResult::error(format!("Failed to send SMS: {}", e)),
        }
    }

    /// Handle OTP generation hooks
    fn handle_otp_send(&self, context: &HookContext) -> HookResult {
        let phone = match context.get_string("phone") {
            Some(p) => p,
            None => return HookResult::continue_flow(), // No phone, skip
        };

        let otp_code = match context.get_string("otp_code") {
            Some(c) => c,
            None => return HookResult::error("Missing OTP code"),
        };

        let message = format!("Your verification code is: {}. Valid for 5 minutes.", otp_code);

        match self.send_sms(phone, &message) {
            Ok(message_id) => HookResult::continue_flow().with_extra(serde_json::json!({
                "message_id": message_id,
                "delivery_method": "sms"
            })),
            Err(e) => HookResult::error(format!("Failed to send OTP via SMS: {}", e)),
        }
    }
}

impl VaultaraPlugin for SmsProviderPlugin {
    const NAME: &'static str = "sms-provider";
    const VERSION: &'static str = "1.0.0";
    const DISPLAY_NAME: &'static str = "Twilio SMS Provider";

    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        let sms_config: SmsConfig = config.into_typed()?;

        // Validate required fields
        if sms_config.api_key.is_empty() {
            return Err(PluginError::Configuration("api_key is required".to_string()));
        }
        if sms_config.sender_id.is_empty() {
            return Err(PluginError::Configuration(
                "sender_id is required".to_string(),
            ));
        }

        self.config = Some(sms_config);
        self.initialized = true;
        Ok(())
    }

    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
        if !self.initialized {
            return HookResult::error("Plugin not initialized");
        }

        match hook {
            // Handle notification sending
            hooks::POST_NOTIFICATION => self.handle_notification(context),

            // Handle OTP sending
            hooks::POST_MFA_CHALLENGE => self.handle_otp_send(context),

            // Handle password reset notification
            hooks::POST_PASSWORD_RESET => {
                let phone = match context.get_string("phone") {
                    Some(p) => p,
                    None => return HookResult::continue_flow(),
                };

                let reset_link = context.get_string("reset_link").unwrap_or("N/A");
                let message = format!(
                    "Password reset requested. Click here to reset: {}",
                    reset_link
                );

                match self.send_sms(phone, &message) {
                    Ok(message_id) => HookResult::continue_flow().with_extra(serde_json::json!({
                        "sms_message_id": message_id
                    })),
                    Err(e) => {
                        // Log error but don't block the flow
                        eprintln!("[SMS Plugin] Failed to send password reset SMS: {}", e);
                        HookResult::continue_flow()
                    }
                }
            }

            // For other hooks, just continue
            _ => HookResult::continue_flow(),
        }
    }

    fn shutdown(&mut self) -> Result<(), PluginError> {
        self.initialized = false;
        self.config = None;
        Ok(())
    }

    fn health_check(&self) -> bool {
        self.initialized && self.config.is_some()
    }
}

// Register the plugin - generates all FFI exports
vaultara_plugin!(SmsProviderPlugin);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_config() -> PluginConfig {
        PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "api_key": "test-api-key",
                "sender_id": "+15551234567",
                "api_url": "https://api.twilio.com/2010-04-01"
            }))
            .unwrap(),
        )
    }

    #[test]
    fn test_plugin_init() {
        let mut plugin = SmsProviderPlugin::default();
        let result = plugin.init(create_test_config());
        assert!(result.is_ok());
        assert!(plugin.initialized);
    }

    #[test]
    fn test_plugin_init_missing_api_key() {
        let mut plugin = SmsProviderPlugin::default();
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "sender_id": "+15551234567"
            }))
            .unwrap(),
        );

        let result = plugin.init(config);
        assert!(result.is_err());
    }

    #[test]
    fn test_format_phone_number() {
        let mut plugin = SmsProviderPlugin::default();
        plugin.init(create_test_config()).unwrap();

        // Phone with country code
        assert_eq!(plugin.format_phone_number("+447700900000"), "+447700900000");

        // Phone without country code
        assert_eq!(plugin.format_phone_number("5551234567"), "+15551234567");
    }

    #[test]
    fn test_notification_hook() {
        let mut plugin = SmsProviderPlugin::default();
        plugin.init(create_test_config()).unwrap();

        let mut data = HashMap::new();
        data.insert("recipient".to_string(), serde_json::json!("+15559876543"));
        data.insert("message".to_string(), serde_json::json!("Test message"));
        data.insert("channel".to_string(), serde_json::json!("sms"));

        let context = HookContext {
            tenant_id: uuid::Uuid::new_v4(),
            user_id: None,
            session_id: None,
            ip_address: None,
            user_agent: None,
            data,
            config: HashMap::new(),
        };

        let result = plugin.execute_hook(hooks::POST_NOTIFICATION, &context);
        assert!(result.continue_processing);
        assert!(result.extra_data.is_some());
    }

    #[test]
    fn test_otp_hook() {
        let mut plugin = SmsProviderPlugin::default();
        plugin.init(create_test_config()).unwrap();

        let mut data = HashMap::new();
        data.insert("phone".to_string(), serde_json::json!("+15559876543"));
        data.insert("otp_code".to_string(), serde_json::json!("123456"));

        let context = HookContext {
            tenant_id: uuid::Uuid::new_v4(),
            user_id: None,
            session_id: None,
            ip_address: None,
            user_agent: None,
            data,
            config: HashMap::new(),
        };

        let result = plugin.execute_hook(hooks::POST_MFA_CHALLENGE, &context);
        assert!(result.continue_processing);
    }

    #[test]
    fn test_health_check() {
        let mut plugin = SmsProviderPlugin::default();
        assert!(!plugin.health_check());

        plugin.init(create_test_config()).unwrap();
        assert!(plugin.health_check());

        plugin.shutdown().unwrap();
        assert!(!plugin.health_check());
    }
}
