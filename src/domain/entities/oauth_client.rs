//! OAuth Client entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

/// Grant type enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "grant_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum GrantType {
    AuthorizationCode,
    ClientCredentials,
    Password,
    RefreshToken,
    Implicit,
}

/// OAuth Client entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct OAuthClient {
    pub id: Uuid,
    pub tenant_id: Uuid,

    // Client credentials
    pub client_id: String,
    #[serde(skip_serializing)]
    pub client_secret_hash: Option<String>,

    // Client info
    pub name: String,
    pub description: Option<String>,
    pub logo_url: Option<String>,

    // Client type
    pub is_public: bool,
    pub is_enabled: bool,

    // OAuth2 configuration
    pub redirect_uris: Vec<String>,
    pub allowed_grant_types: Vec<GrantType>,
    pub allowed_scopes: Vec<String>,
    pub default_scopes: Vec<String>,

    // PKCE
    pub require_pkce: bool,

    // Token configuration
    pub access_token_lifetime_seconds: Option<i32>,
    pub refresh_token_lifetime_seconds: Option<i32>,

    // Consent
    pub require_consent: bool,

    // URLs
    pub homepage_url: Option<String>,
    pub terms_url: Option<String>,
    pub privacy_url: Option<String>,

    // Metadata
    pub metadata: serde_json::Value,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl OAuthClient {
    /// Check if the client is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Check if a grant type is allowed
    pub fn is_grant_type_allowed(&self, grant_type: &GrantType) -> bool {
        self.allowed_grant_types.contains(grant_type)
    }

    /// Check if a redirect URI is valid
    pub fn is_redirect_uri_valid(&self, uri: &str) -> bool {
        self.redirect_uris.contains(&uri.to_string())
    }
}
