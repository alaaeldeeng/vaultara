//! Vaultara HTTP client

use std::time::Duration;
use uuid::Uuid;

use crate::config::VaultaraConfig;
use crate::error::Error;
use crate::types::*;

/// Vaultara SDK client for interacting with Vaultara IAM
#[derive(Clone)]
pub struct VaultaraClient {
    config: VaultaraConfig,
    #[cfg(feature = "async")]
    http: reqwest::Client,
}

impl VaultaraClient {
    /// Create a new Vaultara client
    #[cfg(feature = "async")]
    pub fn new(config: VaultaraConfig) -> Result<Self, Error> {
        config.validate()?;

        let mut builder =
            reqwest::Client::builder().timeout(Duration::from_secs(config.timeout_seconds));

        if !config.verify_tls {
            builder = builder.danger_accept_invalid_certs(true);
        }

        if let Some(ua) = &config.user_agent {
            builder = builder.user_agent(ua);
        } else {
            builder =
                builder.user_agent(format!("vaultara-sdk-rust/{}", env!("CARGO_PKG_VERSION")));
        }

        let http = builder
            .build()
            .map_err(|e| Error::Config(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self { config, http })
    }

    /// Create a client from environment variables
    #[cfg(feature = "async")]
    pub fn from_env() -> Result<Self, Error> {
        let config = crate::config::VaultaraConfigBuilder::new()
            .from_env()
            .build()?;
        Self::new(config)
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Get the configured tenant ID
    pub fn tenant_id(&self) -> Option<&str> {
        self.config.tenant_id.as_deref()
    }

    // ============================================
    // TOKEN OPERATIONS
    // ============================================

    /// Validate an access token
    ///
    /// # Example
    /// ```rust,no_run
    /// # use vaultara_sdk::{VaultaraClient, VaultaraConfig};
    /// # async fn example() -> vaultara_sdk::Result<()> {
    /// let client = VaultaraClient::new(VaultaraConfig::new("http://localhost:8080"))?;
    /// let result = client.validate_token("user-token").await?;
    /// if result.valid {
    ///     println!("Token is valid for user: {}", result.username.unwrap_or_default());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "async")]
    pub async fn validate_token(&self, token: &str) -> Result<TokenValidation, Error> {
        self.validate_token_with_requirements(token, None, None)
            .await
    }

    /// Validate an access token with required scopes and/or permissions
    ///
    /// # Example
    /// ```rust,no_run
    /// # use vaultara_sdk::{VaultaraClient, VaultaraConfig};
    /// # async fn example() -> vaultara_sdk::Result<()> {
    /// let client = VaultaraClient::new(VaultaraConfig::new("http://localhost:8080"))?;
    /// let result = client
    ///     .validate_token_with_requirements(
    ///         "user-token",
    ///         Some(vec!["read:users".to_string()]),
    ///         Some(vec!["users:read".to_string()]),
    ///     )
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "async")]
    pub async fn validate_token_with_requirements(
        &self,
        token: &str,
        required_scopes: Option<Vec<String>>,
        required_permissions: Option<Vec<String>>,
    ) -> Result<TokenValidation, Error> {
        let url = self.config.build_url("/api/v1/integration/validate");
        let request = ValidateTokenRequest {
            token: token.to_string(),
            required_scopes,
            required_permissions,
        };

        let mut req = self.http.post(&url).json(&request);

        if let Some(auth) = self.config.auth_header() {
            req = req.header("Authorization", auth);
        }

        let response = req.send().await?;
        self.handle_response(response).await
    }

    // ============================================
    // PERMISSION OPERATIONS
    // ============================================

    /// Check if a user has a specific permission
    ///
    /// # Example
    /// ```rust,no_run
    /// # use vaultara_sdk::{VaultaraClient, VaultaraConfig};
    /// # async fn example() -> vaultara_sdk::Result<()> {
    /// let client = VaultaraClient::new(VaultaraConfig::new("http://localhost:8080"))?;
    /// let allowed = client
    ///     .check_permission("tenant-id", "user-id", "orders", "create")
    ///     .await?;
    /// if allowed {
    ///     println!("User can create orders!");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "async")]
    pub async fn check_permission(
        &self,
        tenant_id: &str,
        user_id: &str,
        resource: &str,
        action: &str,
    ) -> Result<bool, Error> {
        let result = self
            .check_permission_detailed(tenant_id, user_id, resource, action, None)
            .await?;
        Ok(result.allowed)
    }

    /// Check permission with additional context for ABAC evaluation
    #[cfg(feature = "async")]
    pub async fn check_permission_detailed(
        &self,
        tenant_id: &str,
        user_id: &str,
        resource: &str,
        action: &str,
        context: Option<serde_json::Value>,
    ) -> Result<PermissionCheck, Error> {
        let url = self.config.build_url(&format!(
            "/api/v1/tenants/{}/integration/check-permission",
            tenant_id
        ));

        let user_uuid =
            Uuid::parse_str(user_id).map_err(|_| Error::Config("Invalid user_id".to_string()))?;

        let request = CheckPermissionRequest {
            user_id: user_uuid,
            resource: resource.to_string(),
            action: action.to_string(),
            context,
        };

        let mut req = self.http.post(&url).json(&request);

        if let Some(auth) = self.config.auth_header() {
            req = req.header("Authorization", auth);
        }

        let response = req.send().await?;
        self.handle_response(response).await
    }

    /// Check multiple permissions at once
    ///
    /// # Example
    /// ```rust,no_run
    /// # use vaultara_sdk::{VaultaraClient, VaultaraConfig, PermissionToCheck};
    /// # async fn example() -> vaultara_sdk::Result<()> {
    /// let client = VaultaraClient::new(VaultaraConfig::new("http://localhost:8080"))?;
    /// let results = client
    ///     .batch_check_permissions(
    ///         "tenant-id",
    ///         "user-id",
    ///         vec![
    ///             PermissionToCheck::new("orders", "read"),
    ///             PermissionToCheck::new("orders", "create"),
    ///             PermissionToCheck::new("users", "delete"),
    ///         ],
    ///     )
    ///     .await?;
    /// for result in results.results {
    ///     println!("{} {} -> {}", result.resource, result.action, result.allowed);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "async")]
    pub async fn batch_check_permissions(
        &self,
        tenant_id: &str,
        user_id: &str,
        checks: Vec<PermissionToCheck>,
    ) -> Result<BatchPermissionCheck, Error> {
        let url = self.config.build_url(&format!(
            "/api/v1/tenants/{}/integration/check-permissions",
            tenant_id
        ));

        let user_uuid =
            Uuid::parse_str(user_id).map_err(|_| Error::Config("Invalid user_id".to_string()))?;

        let request = BatchCheckPermissionRequest {
            user_id: user_uuid,
            checks,
        };

        let mut req = self.http.post(&url).json(&request);

        if let Some(auth) = self.config.auth_header() {
            req = req.header("Authorization", auth);
        }

        let response = req.send().await?;
        self.handle_response(response).await
    }

    // ============================================
    // USER OPERATIONS
    // ============================================

    /// Get detailed user information
    ///
    /// # Example
    /// ```rust,no_run
    /// # use vaultara_sdk::{VaultaraClient, VaultaraConfig};
    /// # async fn example() -> vaultara_sdk::Result<()> {
    /// let client = VaultaraClient::new(VaultaraConfig::new("http://localhost:8080"))?;
    /// let user = client.get_user("tenant-id", "user-id").await?;
    /// println!("User: {} ({})", user.username, user.email);
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "async")]
    pub async fn get_user(&self, tenant_id: &str, user_id: &str) -> Result<UserInfo, Error> {
        let url = self.config.build_url(&format!(
            "/api/v1/tenants/{}/integration/users/{}",
            tenant_id, user_id
        ));

        let mut req = self.http.get(&url);

        if let Some(auth) = self.config.auth_header() {
            req = req.header("Authorization", auth);
        }

        let response = req.send().await?;
        self.handle_response(response).await
    }

    // ============================================
    // SESSION OPERATIONS
    // ============================================

    /// Validate a session token
    ///
    /// # Example
    /// ```rust,no_run
    /// # use vaultara_sdk::{VaultaraClient, VaultaraConfig};
    /// # async fn example() -> vaultara_sdk::Result<()> {
    /// let client = VaultaraClient::new(VaultaraConfig::new("http://localhost:8080"))?;
    /// let session = client.validate_session("session-token").await?;
    /// if session.valid {
    ///     println!("Session is valid!");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "async")]
    pub async fn validate_session(&self, token: &str) -> Result<SessionValidation, Error> {
        let url = self
            .config
            .build_url("/api/v1/integration/session/validate");

        let mut req = self.http.get(&url).query(&[("token", token)]);

        if let Some(auth) = self.config.auth_header() {
            req = req.header("Authorization", auth);
        }

        let response = req.send().await?;
        self.handle_response(response).await
    }

    // ============================================
    // HELPER METHODS
    // ============================================

    /// Handle HTTP response and parse JSON
    #[cfg(feature = "async")]
    async fn handle_response<T: serde::de::DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, Error> {
        let status = response.status();

        if status.is_success() {
            response.json().await.map_err(Error::from)
        } else {
            let error_text = response.text().await.unwrap_or_default();

            match status.as_u16() {
                401 => Err(Error::Auth(error_text)),
                403 => Err(Error::PermissionDenied(error_text)),
                404 => Err(Error::NotFound(error_text)),
                429 => Err(Error::RateLimited),
                500..=599 => Err(Error::Server(error_text)),
                _ => Err(Error::Http(format!("{}: {}", status, error_text))),
            }
        }
    }
}

// ============================================
// CONVENIENCE METHODS
// ============================================

impl VaultaraClient {
    /// Quick check if user has any of the specified permissions
    #[cfg(feature = "async")]
    pub async fn has_any_permission(
        &self,
        tenant_id: &str,
        user_id: &str,
        permissions: &[(&str, &str)], // (resource, action) pairs
    ) -> Result<bool, Error> {
        let checks: Vec<PermissionToCheck> = permissions
            .iter()
            .map(|(r, a)| PermissionToCheck::new(*r, *a))
            .collect();

        let results = self
            .batch_check_permissions(tenant_id, user_id, checks)
            .await?;

        Ok(results.results.iter().any(|r| r.allowed))
    }

    /// Quick check if user has all of the specified permissions
    #[cfg(feature = "async")]
    pub async fn has_all_permissions(
        &self,
        tenant_id: &str,
        user_id: &str,
        permissions: &[(&str, &str)], // (resource, action) pairs
    ) -> Result<bool, Error> {
        let checks: Vec<PermissionToCheck> = permissions
            .iter()
            .map(|(r, a)| PermissionToCheck::new(*r, *a))
            .collect();

        let results = self
            .batch_check_permissions(tenant_id, user_id, checks)
            .await?;

        Ok(results.results.iter().all(|r| r.allowed))
    }

    /// Check if a token is valid (simple boolean check)
    #[cfg(feature = "async")]
    pub async fn is_token_valid(&self, token: &str) -> bool {
        self.validate_token(token)
            .await
            .map(|v| v.valid)
            .unwrap_or(false)
    }
}

impl std::fmt::Debug for VaultaraClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultaraClient")
            .field("base_url", &self.config.base_url)
            .field("has_api_key", &self.config.api_key.is_some())
            .finish()
    }
}
