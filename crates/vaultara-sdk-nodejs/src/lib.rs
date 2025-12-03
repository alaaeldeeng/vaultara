//! Vaultara SDK for Node.js
//!
//! Native Node.js bindings for Vaultara IAM platform using napi-rs.

#![deny(clippy::all)]

use napi_derive::napi;
use serde::{Deserialize, Serialize};

mod client;

pub use client::VaultaraClient;

/// Token validation result
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenValidation {
    /// Whether the token is valid
    pub valid: bool,
    /// User ID if valid
    pub user_id: Option<String>,
    /// Username if valid
    pub username: Option<String>,
    /// Email if valid
    pub email: Option<String>,
    /// Tenant ID
    pub tenant_id: Option<String>,
    /// Token expiration time (ISO 8601)
    pub expires_at: Option<String>,
    /// Token scopes
    pub scopes: Vec<String>,
    /// User roles
    pub roles: Vec<String>,
    /// Error message if invalid
    pub error: Option<String>,
}

/// Permission check result
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionCheck {
    /// Whether the permission is allowed
    pub allowed: bool,
    /// Reason for the decision
    pub reason: Option<String>,
    /// Matching policy name
    pub policy: Option<String>,
}

/// Batch permission result
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchPermissionResult {
    /// Resource checked
    pub resource: String,
    /// Action checked
    pub action: String,
    /// Whether allowed
    pub allowed: bool,
}

/// Batch permission check response
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchPermissionResponse {
    /// Results for each permission
    pub results: Vec<BatchPermissionResult>,
    /// All permissions allowed
    pub all_allowed: bool,
}

/// User information
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    /// User ID
    pub id: String,
    /// Username
    pub username: String,
    /// Email
    pub email: String,
    /// Email verified
    pub email_verified: bool,
    /// First name
    pub first_name: Option<String>,
    /// Last name
    pub last_name: Option<String>,
    /// Full name
    pub name: Option<String>,
    /// Profile picture URL
    pub picture: Option<String>,
    /// User roles
    pub roles: Vec<String>,
    /// User groups
    pub groups: Vec<String>,
}

/// Session validation result
#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionValidation {
    /// Whether the session is valid
    pub valid: bool,
    /// Session ID
    pub session_id: Option<String>,
    /// User ID
    pub user_id: Option<String>,
    /// Username
    pub username: Option<String>,
    /// Tenant ID
    pub tenant_id: Option<String>,
    /// Expiration time (ISO 8601)
    pub expires_at: Option<String>,
    /// Error message if invalid
    pub error: Option<String>,
}

/// SDK configuration
#[napi(object)]
#[derive(Debug, Clone)]
pub struct VaultaraConfig {
    /// Base URL of the Vaultara server
    pub base_url: String,
    /// API key for authentication
    pub api_key: Option<String>,
    /// Request timeout in milliseconds
    pub timeout_ms: Option<u32>,
}
