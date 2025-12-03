//! Geo-Restriction Plugin for Vaultara
//!
//! This plugin demonstrates how to create a native plugin that restricts
//! access based on geographic location. It can be used to:
//!
//! - Allow access only from specific countries
//! - Block access from specific regions
//! - Require additional verification for suspicious locations
//!
//! # Configuration
//!
//! ```json
//! {
//!     "allowed_countries": ["US", "CA", "MX"],
//!     "blocked_countries": ["KP", "IR"],
//!     "require_mfa_countries": ["RU", "CN"],
//!     "allow_unknown": false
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
//! - Linux: `target/release/libvaultara_plugin_geo_restriction.so`
//! - macOS: `target/release/libvaultara_plugin_geo_restriction.dylib`
//! - Windows: `target/release/vaultara_plugin_geo_restriction.dll`

use serde::{Deserialize, Serialize};
use vaultara_plugin_sdk::prelude::*;
use vaultara_plugin_sdk::vaultara_plugin;

/// Configuration for the geo-restriction plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoConfig {
    /// Countries where access is allowed (ISO 3166-1 alpha-2 codes)
    #[serde(default)]
    pub allowed_countries: Vec<String>,
    
    /// Countries where access is blocked (ISO 3166-1 alpha-2 codes)
    #[serde(default)]
    pub blocked_countries: Vec<String>,
    
    /// Countries that require MFA (ISO 3166-1 alpha-2 codes)
    #[serde(default)]
    pub require_mfa_countries: Vec<String>,
    
    /// Whether to allow access when country cannot be determined
    #[serde(default)]
    pub allow_unknown: bool,
    
    /// Custom message for blocked access
    #[serde(default)]
    pub blocked_message: Option<String>,
}

impl Default for GeoConfig {
    fn default() -> Self {
        Self {
            allowed_countries: vec![],
            blocked_countries: vec![],
            require_mfa_countries: vec![],
            allow_unknown: true,
            blocked_message: None,
        }
    }
}

/// Geo-restriction plugin
pub struct GeoRestrictionPlugin {
    config: Option<GeoConfig>,
    initialized: bool,
}

impl Default for GeoRestrictionPlugin {
    fn default() -> Self {
        Self {
            config: None,
            initialized: false,
        }
    }
}

impl GeoRestrictionPlugin {
    /// Get the country code from the context
    fn get_country_code(&self, context: &HookContext) -> Option<String> {
        // Try to get from explicit geo data
        if let Some(country) = context.get_string("country_code") {
            return Some(country.to_uppercase());
        }
        
        // Try to get from geo object
        if let Some(geo) = context.data.get("geo") {
            if let Some(country) = geo.get("country_code").and_then(|c| c.as_str()) {
                return Some(country.to_uppercase());
            }
        }
        
        None
    }
    
    /// Check if a country is in the list
    fn is_country_in_list(&self, country: &str, list: &[String]) -> bool {
        list.iter().any(|c| c.eq_ignore_ascii_case(country))
    }
    
    /// Process the geo restriction logic
    fn check_access(&self, context: &HookContext) -> HookResult {
        let config = match &self.config {
            Some(c) => c,
            None => return HookResult::error("Plugin not configured"),
        };
        
        let country = match self.get_country_code(context) {
            Some(c) => c,
            None => {
                if config.allow_unknown {
                    return HookResult::continue_flow();
                } else {
                    return HookResult::stop("Unable to determine location - access denied");
                }
            }
        };
        
        // Check if country is blocked
        if self.is_country_in_list(&country, &config.blocked_countries) {
            let message = config.blocked_message.clone()
                .unwrap_or_else(|| format!("Access denied from country: {}", country));
            return HookResult::stop(message);
        }
        
        // Check if allowed list is specified and country is not in it
        if !config.allowed_countries.is_empty() 
            && !self.is_country_in_list(&country, &config.allowed_countries) 
        {
            let message = config.blocked_message.clone()
                .unwrap_or_else(|| format!("Access not allowed from country: {}", country));
            return HookResult::stop(message);
        }
        
        // Check if country requires MFA
        if self.is_country_in_list(&country, &config.require_mfa_countries) {
            return HookResult::continue_flow()
                .with_extra(serde_json::json!({
                    "require_mfa": true,
                    "mfa_reason": "geo_restriction",
                    "country": country
                }));
        }
        
        HookResult::continue_flow()
    }
}

impl VaultaraPlugin for GeoRestrictionPlugin {
    const NAME: &'static str = "geo-restriction";
    const VERSION: &'static str = "1.0.0";
    const DISPLAY_NAME: &'static str = "Geographic Access Restriction";

    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        // Parse configuration into typed struct
        self.config = Some(config.into_typed::<GeoConfig>()?);
        self.initialized = true;
        Ok(())
    }

    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
        if !self.initialized {
            return HookResult::error("Plugin not initialized");
        }
        
        match hook {
            // Check geo restrictions before authentication
            hooks::PRE_AUTH => self.check_access(context),
            
            // Check geo restrictions before session creation
            hooks::PRE_SESSION_CREATE => self.check_access(context),
            
            // Check geo restrictions before access checks
            hooks::PRE_ACCESS_CHECK => self.check_access(context),
            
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

// Register the plugin - this generates all FFI exports
vaultara_plugin!(GeoRestrictionPlugin);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use uuid::Uuid;

    fn create_context_with_country(country: &str) -> HookContext {
        let mut data = HashMap::new();
        data.insert("country_code".to_string(), serde_json::json!(country));
        
        HookContext {
            tenant_id: Uuid::new_v4(),
            user_id: Some(Uuid::new_v4()),
            session_id: None,
            ip_address: Some("1.2.3.4".to_string()),
            user_agent: None,
            data,
            config: HashMap::new(),
        }
    }

    #[test]
    fn test_blocked_country() {
        let mut plugin = GeoRestrictionPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "blocked_countries": ["KP", "IR"]
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        let context = create_context_with_country("KP");
        let result = plugin.execute_hook(hooks::PRE_AUTH, &context);
        
        assert!(!result.continue_processing);
        assert!(result.error.is_some());
    }

    #[test]
    fn test_allowed_country() {
        let mut plugin = GeoRestrictionPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "allowed_countries": ["US", "CA"]
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        let context = create_context_with_country("US");
        let result = plugin.execute_hook(hooks::PRE_AUTH, &context);
        
        assert!(result.continue_processing);
        assert!(result.error.is_none());
    }

    #[test]
    fn test_require_mfa_country() {
        let mut plugin = GeoRestrictionPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "require_mfa_countries": ["RU", "CN"]
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        let context = create_context_with_country("RU");
        let result = plugin.execute_hook(hooks::PRE_AUTH, &context);
        
        assert!(result.continue_processing);
        assert!(result.extra_data.is_some());
        
        let extra = result.extra_data.unwrap();
        assert_eq!(extra["require_mfa"], true);
    }

    #[test]
    fn test_unknown_country_blocked() {
        let mut plugin = GeoRestrictionPlugin::default();
        
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "allow_unknown": false
            })).unwrap()
        );
        
        plugin.init(config).unwrap();
        
        let context = HookContext {
            tenant_id: Uuid::new_v4(),
            user_id: None,
            session_id: None,
            ip_address: Some("1.2.3.4".to_string()),
            user_agent: None,
            data: HashMap::new(),
            config: HashMap::new(),
        };
        
        let result = plugin.execute_hook(hooks::PRE_AUTH, &context);
        
        assert!(!result.continue_processing);
    }
}
