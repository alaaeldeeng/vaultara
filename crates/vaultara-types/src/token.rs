//! Token-related types

use chrono::{DateTime, Utc};
use uuid::Uuid;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use schemars::JsonSchema;

/// Token validation result
#[derive(Debug, Default, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct TokenValidation {
    /// Whether the token is valid
    pub valid: bool,
    /// User ID if valid
    pub user_id: Option<Uuid>,
    /// Username if valid
    pub username: Option<String>,
    /// Email if valid
    pub email: Option<String>,
    /// Tenant ID
    pub tenant_id: Option<Uuid>,
    /// Token expiration time
    pub expires_at: Option<DateTime<Utc>>,
    /// Token scopes
    pub scopes: Vec<String>,
    /// User roles
    pub roles: Vec<String>,
    /// Error message if invalid
    pub error: Option<String>,
}

/// Token introspection response (RFC 7662)
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct TokenIntrospection {
    /// Whether the token is active
    pub active: bool,
    /// Token scope
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub scope: Option<String>,
    /// Client ID
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub client_id: Option<String>,
    /// Username
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub username: Option<String>,
    /// Token type
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub token_type: Option<String>,
    /// Expiration time (Unix timestamp)
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub exp: Option<i64>,
    /// Issued at time (Unix timestamp)
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub iat: Option<i64>,
    /// Not before time (Unix timestamp)
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub nbf: Option<i64>,
    /// Subject (user ID)
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub sub: Option<String>,
    /// Audience
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub aud: Option<String>,
    /// Issuer
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub iss: Option<String>,
    /// JWT ID
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub jti: Option<String>,
}
