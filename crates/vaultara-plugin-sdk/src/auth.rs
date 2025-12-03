//! Authentication provider traits

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{PluginConfig, PluginContext, PluginResult};

/// Authentication request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequest {
    /// User ID
    pub user_id: Uuid,
    /// Username
    pub username: String,
    /// Authentication method (e.g., "totp", "sms", "hardware")
    pub method: String,
    /// Authentication credential/code
    pub credential: String,
    /// Additional parameters
    pub params: HashMap<String, serde_json::Value>,
    /// Context
    pub context: PluginContext,
}

/// Authentication response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    /// Whether authentication succeeded
    pub success: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Additional data to store
    pub metadata: HashMap<String, serde_json::Value>,
    /// Whether to continue to next factor
    pub continue_flow: bool,
}

impl AuthResponse {
    /// Create a successful response
    pub fn success() -> Self {
        Self {
            success: true,
            error: None,
            metadata: HashMap::new(),
            continue_flow: false,
        }
    }

    /// Create a failed response
    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            success: false,
            error: Some(error.into()),
            metadata: HashMap::new(),
            continue_flow: false,
        }
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }
}

/// MFA enrollment request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrollmentRequest {
    /// User ID
    pub user_id: Uuid,
    /// Username
    pub username: String,
    /// Email
    pub email: Option<String>,
    /// Phone number
    pub phone: Option<String>,
    /// Additional parameters
    pub params: HashMap<String, serde_json::Value>,
    /// Context
    pub context: PluginContext,
}

/// MFA enrollment response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrollmentResponse {
    /// Whether enrollment started successfully
    pub success: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Challenge ID (for verification)
    pub challenge_id: Option<String>,
    /// Data to return to user (e.g., QR code, setup instructions)
    pub setup_data: HashMap<String, serde_json::Value>,
    /// Secret to store (encrypted)
    pub secret: Option<String>,
}

impl EnrollmentResponse {
    /// Create a successful enrollment response
    pub fn success(challenge_id: String) -> Self {
        Self {
            success: true,
            error: None,
            challenge_id: Some(challenge_id),
            setup_data: HashMap::new(),
            secret: None,
        }
    }

    /// Create a failed enrollment response
    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            success: false,
            error: Some(error.into()),
            challenge_id: None,
            setup_data: HashMap::new(),
            secret: None,
        }
    }
}

/// Authentication provider trait
pub trait AuthenticationProvider: Send + Sync {
    /// Provider name (unique identifier)
    fn name(&self) -> &str;

    /// Display name for UI
    fn display_name(&self) -> &str;

    /// Description
    fn description(&self) -> &str {
        ""
    }

    /// Whether this is an MFA method
    fn is_mfa(&self) -> bool {
        true
    }

    /// Initialize the provider
    fn initialize(&mut self, config: PluginConfig) -> PluginResult<()>;

    /// Start enrollment for a user
    async fn start_enrollment(
        &self,
        request: EnrollmentRequest,
    ) -> PluginResult<EnrollmentResponse>;

    /// Verify enrollment
    async fn verify_enrollment(
        &self,
        challenge_id: &str,
        code: &str,
        context: &PluginContext,
    ) -> PluginResult<bool>;

    /// Authenticate a user
    async fn authenticate(&self, request: AuthRequest) -> PluginResult<AuthResponse>;

    /// Generate a challenge (for push notifications, etc.)
    async fn generate_challenge(&self, _request: &AuthRequest) -> PluginResult<Option<String>> {
        Ok(None)
    }

    /// Check if user has this method enrolled
    async fn is_enrolled(&self, user_id: Uuid) -> PluginResult<bool>;

    /// Revoke enrollment for a user
    async fn revoke_enrollment(&self, user_id: Uuid) -> PluginResult<()>;
}

/// Hardware token provider trait (extends AuthenticationProvider)
pub trait HardwareTokenProvider: AuthenticationProvider {
    /// Get device information
    async fn get_device_info(&self, user_id: Uuid) -> PluginResult<Option<DeviceInfo>>;

    /// Register a new device
    async fn register_device(&self, user_id: Uuid, device_data: &[u8]) -> PluginResult<DeviceInfo>;

    /// Verify device signature
    async fn verify_signature(
        &self,
        user_id: Uuid,
        challenge: &[u8],
        signature: &[u8],
    ) -> PluginResult<bool>;
}

/// Hardware device information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// Device ID
    pub device_id: String,
    /// Device name/label
    pub name: String,
    /// Device type (e.g., "yubikey", "fido2", "fingerprint")
    pub device_type: String,
    /// Registration timestamp
    pub registered_at: chrono::DateTime<chrono::Utc>,
    /// Last used timestamp
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}
