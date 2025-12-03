//! Permission-related types

use std::collections::HashMap;
use uuid::Uuid;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use schemars::JsonSchema;

/// Permission check request
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct PermissionCheckRequest {
    /// User ID
    pub user_id: Uuid,
    /// Resource to check (e.g., "orders", "users")
    pub resource: String,
    /// Action to check (e.g., "read", "write", "delete")
    pub action: String,
    /// Optional context for ABAC evaluation
    #[cfg(feature = "serde")]
    #[serde(default)]
    pub context: HashMap<String, serde_json::Value>,
    /// Optional context for ABAC evaluation (non-serde version)
    #[cfg(not(feature = "serde"))]
    pub context: HashMap<String, String>,
}

/// Permission check response
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct PermissionCheckResponse {
    /// Whether the permission is allowed
    pub allowed: bool,
    /// Reason for the decision
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub reason: Option<String>,
    /// Matching policy name if allowed
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub policy: Option<String>,
}

/// Batch permission check request
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct BatchPermissionCheckRequest {
    /// User ID
    pub user_id: Uuid,
    /// List of permissions to check
    pub permissions: Vec<PermissionItem>,
    /// Optional context for ABAC evaluation
    #[cfg(feature = "serde")]
    #[serde(default)]
    pub context: HashMap<String, serde_json::Value>,
    /// Optional context for ABAC evaluation (non-serde version)
    #[cfg(not(feature = "serde"))]
    pub context: HashMap<String, String>,
}

/// Single permission item
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct PermissionItem {
    /// Resource
    pub resource: String,
    /// Action
    pub action: String,
}

/// Batch permission check response
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct BatchPermissionCheckResponse {
    /// Results for each permission
    pub results: Vec<PermissionResult>,
    /// All permissions allowed
    pub all_allowed: bool,
}

/// Single permission result
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct PermissionResult {
    /// Resource checked
    pub resource: String,
    /// Action checked
    pub action: String,
    /// Whether allowed
    pub allowed: bool,
}
