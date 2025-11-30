//! Request DTOs

use aide::OperationIo;
use schemars::JsonSchema;
use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::dto::response::ApiError;

/// Trait for validating requests
pub trait ValidateRequest {
    fn validate_request(&self) -> Result<(), ApiError>;
}

// ============================================
// TENANT REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateTenantRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 100))]
    pub slug: String,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub logo_url: Option<String>,
    #[validate(length(min = 7, max = 7))]
    pub primary_color: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub password_policy: Option<serde_json::Value>,
    pub mfa_enabled: Option<bool>,
    pub mfa_required: Option<bool>,
}

impl ValidateRequest for CreateTenantRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateTenantRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub logo_url: Option<String>,
    #[validate(length(min = 7, max = 7))]
    pub primary_color: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub access_token_lifetime_seconds: Option<i32>,
    pub refresh_token_lifetime_seconds: Option<i32>,
    pub id_token_lifetime_seconds: Option<i32>,
    pub authorization_code_lifetime_seconds: Option<i32>,
    pub password_policy: Option<serde_json::Value>,
    pub mfa_enabled: Option<bool>,
    pub mfa_required: Option<bool>,
}

impl ValidateRequest for UpdateTenantRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// USER REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateUserRequest {
    #[validate(length(min = 1, max = 255))]
    pub username: String,
    #[validate(email, length(max = 255))]
    pub email: String,
    #[validate(length(min = 8, max = 128))]
    pub password: Option<String>,
    #[validate(length(max = 50))]
    pub phone: Option<String>,
    #[validate(length(max = 100))]
    pub first_name: Option<String>,
    #[validate(length(max = 100))]
    pub last_name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    #[validate(length(min = 2, max = 10))]
    pub locale: Option<String>,
    #[validate(length(max = 50))]
    pub timezone: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub email_verified: Option<bool>,
    pub phone_verified: Option<bool>,
    pub status: Option<String>,
}

impl ValidateRequest for CreateUserRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateUserRequest {
    #[validate(length(min = 1, max = 255))]
    pub username: Option<String>,
    #[validate(email, length(max = 255))]
    pub email: Option<String>,
    #[validate(length(min = 8, max = 128))]
    pub password: Option<String>,
    #[validate(length(max = 50))]
    pub phone: Option<String>,
    #[validate(length(max = 100))]
    pub first_name: Option<String>,
    #[validate(length(max = 100))]
    pub last_name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    #[validate(length(min = 2, max = 10))]
    pub locale: Option<String>,
    #[validate(length(max = 50))]
    pub timezone: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub email_verified: Option<bool>,
    pub phone_verified: Option<bool>,
    pub status: Option<String>,
}

impl ValidateRequest for UpdateUserRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct AssignRoleRequest {
    pub role_id: Uuid,
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct AssignGroupRequest {
    pub group_id: Uuid,
}

// ============================================
// ROLE REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateRoleRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub is_composite: Option<bool>,
    pub metadata: Option<serde_json::Value>,
}

impl ValidateRequest for CreateRoleRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateRoleRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub is_composite: Option<bool>,
    pub metadata: Option<serde_json::Value>,
}

impl ValidateRequest for UpdateRoleRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct AssignPermissionRequest {
    pub permission_id: Uuid,
}

// ============================================
// PERMISSION REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreatePermissionRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    #[validate(length(min = 1, max = 100))]
    pub resource: String,
    #[validate(length(min = 1, max = 50))]
    pub action: String,
    pub conditions: Option<serde_json::Value>,
}

impl ValidateRequest for CreatePermissionRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdatePermissionRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    #[validate(length(min = 1, max = 100))]
    pub resource: Option<String>,
    #[validate(length(min = 1, max = 50))]
    pub action: Option<String>,
    pub conditions: Option<serde_json::Value>,
}

impl ValidateRequest for UpdatePermissionRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// GROUP REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateGroupRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub metadata: Option<serde_json::Value>,
}

impl ValidateRequest for CreateGroupRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateGroupRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub metadata: Option<serde_json::Value>,
}

impl ValidateRequest for UpdateGroupRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// OAUTH CLIENT REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateOAuthClientRequest {
    #[validate(length(min = 1, max = 255))]
    pub client_id: String,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub description: Option<String>,
    pub logo_url: Option<String>,
    pub is_public: Option<bool>,
    pub redirect_uris: Vec<String>,
    pub allowed_grant_types: Option<Vec<String>>,
    pub allowed_scopes: Option<Vec<String>>,
    pub default_scopes: Option<Vec<String>>,
    pub require_pkce: Option<bool>,
    pub access_token_lifetime_seconds: Option<i32>,
    pub refresh_token_lifetime_seconds: Option<i32>,
    pub require_consent: Option<bool>,
    pub homepage_url: Option<String>,
    pub terms_url: Option<String>,
    pub privacy_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

impl ValidateRequest for CreateOAuthClientRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))?;

        if self.redirect_uris.is_empty() {
            return Err(ApiError::validation(
                "At least one redirect_uri is required",
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateOAuthClientRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub logo_url: Option<String>,
    pub is_public: Option<bool>,
    pub is_enabled: Option<bool>,
    pub redirect_uris: Option<Vec<String>>,
    pub allowed_grant_types: Option<Vec<String>>,
    pub allowed_scopes: Option<Vec<String>>,
    pub default_scopes: Option<Vec<String>>,
    pub require_pkce: Option<bool>,
    pub access_token_lifetime_seconds: Option<i32>,
    pub refresh_token_lifetime_seconds: Option<i32>,
    pub require_consent: Option<bool>,
    pub homepage_url: Option<String>,
    pub terms_url: Option<String>,
    pub privacy_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

impl ValidateRequest for UpdateOAuthClientRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// IDENTITY PROVIDER REQUESTS
// ============================================

use crate::domain::entities::{IdpType, PolicyEffect, PolicyStatus};

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateIdentityProviderRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub provider_type: IdpType,
    pub provider_id: Option<String>,
    pub logo_url: Option<String>,

    // OAuth2/OIDC
    pub client_id: Option<String>,
    pub client_secret_encrypted: Option<String>,
    pub authorization_url: Option<String>,
    pub token_url: Option<String>,
    pub userinfo_url: Option<String>,
    pub jwks_url: Option<String>,
    pub scopes: Option<Vec<String>>,

    // SAML
    pub saml_entity_id: Option<String>,
    pub saml_sso_url: Option<String>,
    pub saml_slo_url: Option<String>,
    pub saml_certificate: Option<String>,
    pub saml_signing_certificate: Option<String>,
    pub saml_name_id_format: Option<String>,

    // Settings
    pub attribute_mapping: Option<serde_json::Value>,
    pub auto_create_users: Option<bool>,
    pub update_user_on_login: Option<bool>,
    pub sync_groups: Option<bool>,
    pub default_roles: Option<Vec<String>>,
    pub priority: Option<i32>,
}

impl ValidateRequest for CreateIdentityProviderRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateIdentityProviderRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub provider_id: Option<String>,
    pub logo_url: Option<String>,

    pub client_id: Option<String>,
    pub client_secret_encrypted: Option<String>,
    pub authorization_url: Option<String>,
    pub token_url: Option<String>,
    pub userinfo_url: Option<String>,
    pub jwks_url: Option<String>,
    pub scopes: Option<Vec<String>>,

    pub saml_entity_id: Option<String>,
    pub saml_sso_url: Option<String>,
    pub saml_slo_url: Option<String>,
    pub saml_certificate: Option<String>,
    pub saml_signing_certificate: Option<String>,
    pub saml_name_id_format: Option<String>,

    pub attribute_mapping: Option<serde_json::Value>,
    pub auto_create_users: Option<bool>,
    pub update_user_on_login: Option<bool>,
    pub sync_groups: Option<bool>,
    pub default_roles: Option<Vec<String>>,
    pub priority: Option<i32>,
}

impl ValidateRequest for UpdateIdentityProviderRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// ABAC POLICY REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct CreateAbacPolicyRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub effect: PolicyEffect,
    pub priority: Option<i32>,
    #[validate(length(min = 1, max = 255))]
    pub resource_pattern: String,
    pub actions: Vec<String>,
    pub conditions: Option<serde_json::Value>,
    pub status: Option<PolicyStatus>,
}

impl ValidateRequest for CreateAbacPolicyRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct UpdateAbacPolicyRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 255))]
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub effect: Option<PolicyEffect>,
    pub priority: Option<i32>,
    #[validate(length(min = 1, max = 255))]
    pub resource_pattern: Option<String>,
    pub actions: Option<Vec<String>>,
    pub conditions: Option<serde_json::Value>,
    pub status: Option<PolicyStatus>,
}

impl ValidateRequest for UpdateAbacPolicyRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// GROUP LOGIN RESTRICTION REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct CreateGroupLoginRestrictionRequest {
    pub allowed_provider_ids: Option<Vec<Uuid>>,
    pub require_mfa: Option<bool>,
    pub allowed_mfa_types: Option<Vec<String>>,
    pub allowed_ip_ranges: Option<Vec<String>>,
    pub allowed_time_ranges: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct UpdateGroupLoginRestrictionRequest {
    pub allowed_provider_ids: Option<Vec<Uuid>>,
    pub require_mfa: Option<bool>,
    pub allowed_mfa_types: Option<Vec<String>>,
    pub allowed_ip_ranges: Option<Vec<String>>,
    pub allowed_time_ranges: Option<serde_json::Value>,
}

// ============================================
// MFA REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct TotpSetupRequest {
    // No fields needed, secret is generated server-side
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct TotpVerifyRequest {
    #[validate(length(min = 6, max = 8))]
    pub code: String,
    #[serde(default)]
    pub is_backup_code: bool,
}

impl ValidateRequest for TotpVerifyRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// PASSWORD RESET REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct PasswordResetRequest {
    #[validate(email)]
    pub email: String,
}

impl ValidateRequest for PasswordResetRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo, Validate)]
pub struct PasswordResetConfirmRequest {
    pub token: String,
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

impl ValidateRequest for PasswordResetConfirmRequest {
    fn validate_request(&self) -> Result<(), ApiError> {
        Validate::validate(self).map_err(|e| ApiError::validation(e.to_string()))
    }
}

// ============================================
// EMAIL VERIFICATION REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct EmailVerificationRequest {
    pub token: String,
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct ResendVerificationEmailRequest {
    pub email: Option<String>, // Optional, uses current user's email if not provided
}

// ============================================
// SESSION REQUESTS
// ============================================

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct CreateGlobalSessionRequest {
    pub allowed_domains: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct DomainTransferRequest {
    pub target_domain: String,
}

#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct RedeemTransferTokenRequest {
    pub token: String,
}
