//! SDK types for API requests and responses

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Token validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenValidation {
    /// Whether the token is valid
    pub valid: bool,
    /// User ID if token is valid
    pub user_id: Option<Uuid>,
    /// Tenant ID if token is valid
    pub tenant_id: Option<Uuid>,
    /// Username if token is valid
    pub username: Option<String>,
    /// Email if token is valid
    pub email: Option<String>,
    /// User's roles
    pub roles: Vec<String>,
    /// User's permissions
    pub permissions: Vec<String>,
    /// Token scopes
    pub scopes: Vec<String>,
    /// Token expiration timestamp (Unix)
    pub expires_at: Option<i64>,
    /// Error message if validation failed
    pub error: Option<String>,
}

/// Permission check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionCheck {
    /// Whether the permission is granted
    pub allowed: bool,
    /// Reason for the decision
    pub reason: Option<String>,
    /// Matched policy if any
    pub matched_policy: Option<String>,
}

/// Batch permission check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchPermissionCheck {
    /// Results for each check
    pub results: Vec<PermissionCheckResult>,
}

/// Single permission check result in a batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionCheckResult {
    /// Resource that was checked
    pub resource: String,
    /// Action that was checked
    pub action: String,
    /// Whether the permission is granted
    pub allowed: bool,
}

/// User information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    /// User ID
    pub id: Uuid,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Username
    pub username: String,
    /// Email address
    pub email: String,
    /// Whether email is verified
    pub email_verified: bool,
    /// First name
    pub first_name: Option<String>,
    /// Last name
    pub last_name: Option<String>,
    /// Display name
    pub display_name: Option<String>,
    /// Locale
    pub locale: Option<String>,
    /// Timezone
    pub timezone: Option<String>,
    /// User's roles
    pub roles: Vec<RoleInfo>,
    /// User's groups
    pub groups: Vec<GroupInfo>,
    /// User's permissions (as resource:action strings)
    pub permissions: Vec<String>,
    /// Custom metadata
    pub metadata: serde_json::Value,
}

/// Role information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleInfo {
    /// Role ID
    pub id: Uuid,
    /// Role name
    pub name: String,
    /// Display name
    pub display_name: Option<String>,
}

/// Group information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupInfo {
    /// Group ID
    pub id: Uuid,
    /// Group name
    pub name: String,
    /// Group path (hierarchical)
    pub path: String,
}

/// Session validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionValidation {
    /// Whether the session is valid
    pub valid: bool,
    /// Session information if valid
    pub session: Option<SessionInfo>,
    /// User information if valid
    pub user: Option<SessionUserInfo>,
    /// Error message if invalid
    pub error: Option<String>,
}

/// Session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    /// User ID
    pub user_id: Uuid,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Whether session is active
    pub is_active: bool,
    /// Whether MFA is verified
    pub mfa_verified: bool,
    /// Session expiration
    pub expires_at: DateTime<Utc>,
}

/// Basic user info from session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionUserInfo {
    /// User ID
    pub id: Uuid,
    /// Username
    pub username: String,
    /// Email
    pub email: String,
}

/// OAuth2 token response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResponse {
    /// Access token
    pub access_token: String,
    /// Token type (always "Bearer")
    pub token_type: String,
    /// Token lifetime in seconds
    pub expires_in: i64,
    /// Refresh token (optional)
    pub refresh_token: Option<String>,
    /// ID token for OIDC (optional)
    pub id_token: Option<String>,
    /// Granted scopes
    pub scope: String,
}

/// Permission to check in a batch request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionToCheck {
    /// Resource to check
    pub resource: String,
    /// Action to check
    pub action: String,
}

impl PermissionToCheck {
    /// Create a new permission check
    pub fn new(resource: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            resource: resource.into(),
            action: action.into(),
        }
    }
}

/// Internal request types

#[derive(Debug, Serialize)]
pub(crate) struct ValidateTokenRequest {
    pub token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_scopes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_permissions: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub(crate) struct CheckPermissionRequest {
    pub user_id: Uuid,
    pub resource: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub(crate) struct BatchCheckPermissionRequest {
    pub user_id: Uuid,
    pub checks: Vec<PermissionToCheck>,
}
