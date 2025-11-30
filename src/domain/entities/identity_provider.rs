//! Identity Provider entity

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

/// Identity provider type enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Type, PartialEq, Eq)]
#[sqlx(type_name = "idp_type", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum IdpType {
    Oauth2,
    Oidc,
    Saml,
    Ldap,
}

/// Identity provider status enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Type, PartialEq, Eq)]
#[sqlx(type_name = "idp_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum IdpStatus {
    Active,
    Inactive,
    Testing,
}

impl Default for IdpStatus {
    fn default() -> Self {
        Self::Inactive
    }
}

/// Attribute mapping configuration
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Default)]
pub struct AttributeMapping {
    pub email: Option<String>,
    pub name: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub picture: Option<String>,
    pub groups: Option<String>,
}

/// Identity Provider entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct IdentityProvider {
    pub id: Uuid,
    pub tenant_id: Uuid,

    // Provider info
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub provider_type: IdpType,
    pub status: IdpStatus,

    // Provider identification
    pub provider_id: Option<String>,
    pub logo_url: Option<String>,

    // OAuth2/OIDC configuration
    pub client_id: Option<String>,
    #[serde(skip_serializing)]
    pub client_secret_encrypted: Option<String>,
    pub authorization_url: Option<String>,
    pub token_url: Option<String>,
    pub userinfo_url: Option<String>,
    pub jwks_url: Option<String>,
    pub scopes: Option<Vec<String>>,

    // SAML configuration
    pub saml_entity_id: Option<String>,
    pub saml_sso_url: Option<String>,
    pub saml_slo_url: Option<String>,
    #[serde(skip_serializing)]
    pub saml_certificate: Option<String>,
    #[serde(skip_serializing)]
    pub saml_signing_certificate: Option<String>,
    pub saml_name_id_format: Option<String>,

    // Attribute mapping
    pub attribute_mapping: serde_json::Value,

    // Settings
    pub auto_create_users: bool,
    pub update_user_on_login: bool,
    pub sync_groups: bool,
    pub default_roles: Option<Vec<String>>,

    // Priority
    pub priority: i32,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl IdentityProvider {
    /// Check if provider is active
    pub fn is_active(&self) -> bool {
        self.status == IdpStatus::Active && self.deleted_at.is_none()
    }

    /// Get attribute mapping
    pub fn get_attribute_mapping(&self) -> AttributeMapping {
        serde_json::from_value(self.attribute_mapping.clone()).unwrap_or_default()
    }

    /// Check if this is an OAuth/OIDC provider
    pub fn is_oauth(&self) -> bool {
        matches!(self.provider_type, IdpType::Oauth2 | IdpType::Oidc)
    }

    /// Check if this is a SAML provider
    pub fn is_saml(&self) -> bool {
        self.provider_type == IdpType::Saml
    }

    /// Build authorization URL with state and redirect
    pub fn build_authorization_url(&self, state: &str, redirect_uri: &str) -> Option<String> {
        if !self.is_oauth() {
            return None;
        }

        let auth_url = self.authorization_url.as_ref()?;
        let client_id = self.client_id.as_ref()?;
        let scopes = self
            .scopes
            .as_ref()
            .map(|s| s.join(" "))
            .unwrap_or_else(|| "openid profile email".to_string());

        Some(format!(
            "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}",
            auth_url,
            urlencoding::encode(client_id),
            urlencoding::encode(redirect_uri),
            urlencoding::encode(&scopes),
            urlencoding::encode(state)
        ))
    }
}

/// Federated identity linking a user to an external IdP
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct FederatedIdentity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub identity_provider_id: Uuid,

    pub external_id: String,
    pub external_username: Option<String>,
    pub external_email: Option<String>,

    #[serde(skip_serializing)]
    pub access_token_encrypted: Option<String>,
    #[serde(skip_serializing)]
    pub refresh_token_encrypted: Option<String>,
    pub token_expires_at: Option<DateTime<Utc>>,

    pub profile_data: serde_json::Value,

    pub first_login_at: DateTime<Utc>,
    pub last_login_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Group login restriction
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct GroupLoginRestriction {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub group_id: Uuid,

    pub allowed_provider_ids: Option<Vec<Uuid>>,
    pub require_mfa: bool,
    pub allowed_mfa_types: Option<Vec<String>>,

    pub allowed_ip_ranges: Option<Vec<String>>,
    pub allowed_time_ranges: serde_json::Value,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}
