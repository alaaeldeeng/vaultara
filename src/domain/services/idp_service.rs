//! Identity Provider service for federation

use chrono::Utc;
use uuid::Uuid;

use crate::domain::entities::{IdentityProvider, IdpStatus, User};
use crate::domain::services::password_service::generate_secure_token;
use crate::dto::response::ApiError;
use crate::infrastructure::database::Database;

/// Identity Provider service
pub struct IdpService {
    db: Database,
}

impl IdpService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Get active identity providers for a tenant
    pub async fn get_active_providers(
        &self,
        tenant_id: Uuid,
    ) -> Result<Vec<IdentityProvider>, ApiError> {
        self.db
            .get_identity_providers(tenant_id, Some(IdpStatus::Active))
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }

    /// Get login providers for a group (considering restrictions)
    pub async fn get_group_login_providers(
        &self,
        tenant_id: Uuid,
        group_id: Uuid,
    ) -> Result<Vec<IdentityProvider>, ApiError> {
        let restrictions = self
            .db
            .get_group_login_restrictions(group_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        let all_providers = self.get_active_providers(tenant_id).await?;

        if let Some(restrictions) = restrictions {
            if let Some(allowed_ids) = restrictions.allowed_provider_ids {
                if !allowed_ids.is_empty() {
                    return Ok(all_providers
                        .into_iter()
                        .filter(|p| allowed_ids.contains(&p.id))
                        .collect());
                }
            }
        }

        Ok(all_providers)
    }

    /// Generate OAuth state for IdP login
    pub fn generate_oauth_state(tenant_id: Uuid, provider_id: Uuid, redirect_uri: &str) -> String {
        use base64::Engine;
        let data = serde_json::json!({
            "tenant_id": tenant_id.to_string(),
            "provider_id": provider_id.to_string(),
            "redirect_uri": redirect_uri,
            "nonce": generate_secure_token(16),
            "created_at": Utc::now().timestamp()
        });
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(data.to_string())
    }

    /// Parse OAuth state
    pub fn parse_oauth_state(state: &str) -> Result<serde_json::Value, ApiError> {
        use base64::Engine;
        let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(state)
            .map_err(|_| ApiError::bad_request("Invalid state"))?;
        let json_str = String::from_utf8(decoded)
            .map_err(|_| ApiError::bad_request("Invalid state encoding"))?;
        serde_json::from_str(&json_str).map_err(|_| ApiError::bad_request("Invalid state format"))
    }

    /// Build authorization URL for IdP
    pub async fn build_authorization_url(
        &self,
        provider_id: Uuid,
        redirect_uri: &str,
    ) -> Result<String, ApiError> {
        let provider = self
            .db
            .get_identity_provider_by_id(provider_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::not_found("Identity provider not found"))?;

        if !provider.is_active() {
            return Err(ApiError::bad_request("Identity provider is not active"));
        }

        let state = Self::generate_oauth_state(provider.tenant_id, provider_id, redirect_uri);

        provider
            .build_authorization_url(&state, redirect_uri)
            .ok_or_else(|| ApiError::internal("Failed to build authorization URL"))
    }

    /// Exchange authorization code for tokens
    pub async fn exchange_code(
        &self,
        provider_id: Uuid,
        code: &str,
        redirect_uri: &str,
    ) -> Result<TokenExchangeResult, ApiError> {
        let provider = self
            .db
            .get_identity_provider_by_id(provider_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::not_found("Identity provider not found"))?;

        // In a real implementation, this would make HTTP requests to the IdP
        // For now, we return a placeholder
        Err(ApiError::internal(
            "Token exchange not implemented - requires HTTP client",
        ))
    }

    /// Handle IdP callback and create/update user
    pub async fn handle_callback(
        &self,
        provider_id: Uuid,
        external_user: ExternalUserInfo,
    ) -> Result<(User, bool), ApiError> {
        let provider = self
            .db
            .get_identity_provider_by_id(provider_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::not_found("Identity provider not found"))?;

        // Check if federated identity already exists
        let existing = self
            .db
            .get_federated_identity(provider.tenant_id, provider_id, &external_user.id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        if let Some(federated) = existing {
            // User exists, update last login
            self.db
                .update_federated_identity_login(federated.id)
                .await
                .map_err(|e| ApiError::internal(e.to_string()))?;

            let user = self
                .db
                .get_user_by_id(provider.tenant_id, federated.user_id)
                .await
                .map_err(|e| ApiError::internal(e.to_string()))?
                .ok_or_else(|| ApiError::internal("Linked user not found"))?;

            // Update user profile if configured
            if provider.update_user_on_login {
                self.update_user_from_external(&user, &external_user, &provider)
                    .await?;
            }

            return Ok((user, false)); // false = not created
        }

        // No existing federated identity
        if !provider.auto_create_users {
            return Err(ApiError::forbidden(
                "User auto-creation is disabled for this provider",
            ));
        }

        // Create new user
        let user = self
            .create_user_from_external(&external_user, &provider)
            .await?;

        // Create federated identity link
        self.db
            .create_federated_identity(
                user.id,
                provider.tenant_id,
                provider_id,
                &external_user.id,
                external_user.username.as_deref(),
                external_user.email.as_deref(),
                serde_json::to_value(&external_user).unwrap_or_default(),
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Assign default roles
        if let Some(roles) = &provider.default_roles {
            for role_name in roles {
                if let Ok(Some(role)) = self
                    .db
                    .get_role_by_name(provider.tenant_id, role_name)
                    .await
                {
                    self.db
                        .assign_role_to_user(provider.tenant_id, user.id, role.id)
                        .await
                        .ok();
                }
            }
        }

        Ok((user, true)) // true = created
    }

    /// Create user from external identity
    async fn create_user_from_external(
        &self,
        external: &ExternalUserInfo,
        provider: &IdentityProvider,
    ) -> Result<User, ApiError> {
        use crate::dto::request::CreateUserRequest;

        let username = external
            .username
            .clone()
            .or_else(|| {
                external
                    .email
                    .as_ref()
                    .map(|e| e.split('@').next().unwrap_or("user").to_string())
            })
            .unwrap_or_else(|| format!("user_{}", &external.id[..8]));

        let user = self
            .db
            .create_user(
                provider.tenant_id,
                &CreateUserRequest {
                    username,
                    email: external
                        .email
                        .clone()
                        .unwrap_or_else(|| format!("{}@external", external.id)),
                    password: None, // No password for federated users
                    phone: None,
                    first_name: external.given_name.clone(),
                    last_name: external.family_name.clone(),
                    display_name: external.name.clone(),
                    avatar_url: external.picture.clone(),
                    locale: external.locale.clone(),
                    timezone: None,
                    metadata: Some(serde_json::json!({
                        "federated_provider": provider.name,
                        "external_id": external.id
                    })),
                    email_verified: Some(external.email_verified.unwrap_or(false)),
                    phone_verified: None,
                    status: Some("active".to_string()),
                },
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(user)
    }

    /// Update existing user from external identity
    async fn update_user_from_external(
        &self,
        user: &User,
        external: &ExternalUserInfo,
        provider: &IdentityProvider,
    ) -> Result<(), ApiError> {
        use crate::dto::request::UpdateUserRequest;

        self.db
            .update_user(
                provider.tenant_id,
                user.id,
                &UpdateUserRequest {
                    username: None,
                    email: None,
                    password: None,
                    phone: None,
                    first_name: external.given_name.clone(),
                    last_name: external.family_name.clone(),
                    display_name: external.name.clone(),
                    avatar_url: external.picture.clone(),
                    locale: external.locale.clone(),
                    timezone: None,
                    metadata: None,
                    email_verified: None,
                    phone_verified: None,
                    status: None,
                },
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(())
    }
}

/// Token exchange result from IdP
#[derive(Debug, Clone)]
pub struct TokenExchangeResult {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
    pub expires_in: Option<i64>,
    pub token_type: String,
}

/// External user info from IdP
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExternalUserInfo {
    pub id: String,
    pub email: Option<String>,
    pub email_verified: Option<bool>,
    pub name: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub username: Option<String>,
    pub picture: Option<String>,
    pub locale: Option<String>,
    pub raw_claims: Option<serde_json::Value>,
}

impl ExternalUserInfo {
    /// Parse from OIDC claims
    pub fn from_oidc_claims(claims: serde_json::Value) -> Result<Self, ApiError> {
        let sub = claims
            .get("sub")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("Missing 'sub' claim"))?
            .to_string();

        Ok(Self {
            id: sub,
            email: claims
                .get("email")
                .and_then(|v| v.as_str())
                .map(String::from),
            email_verified: claims.get("email_verified").and_then(|v| v.as_bool()),
            name: claims
                .get("name")
                .and_then(|v| v.as_str())
                .map(String::from),
            given_name: claims
                .get("given_name")
                .and_then(|v| v.as_str())
                .map(String::from),
            family_name: claims
                .get("family_name")
                .and_then(|v| v.as_str())
                .map(String::from),
            username: claims
                .get("preferred_username")
                .and_then(|v| v.as_str())
                .map(String::from),
            picture: claims
                .get("picture")
                .and_then(|v| v.as_str())
                .map(String::from),
            locale: claims
                .get("locale")
                .and_then(|v| v.as_str())
                .map(String::from),
            raw_claims: Some(claims),
        })
    }
}
