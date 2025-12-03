//! SDK configuration

use crate::Error;

/// Configuration for the Vaultara client
#[derive(Debug, Clone)]
pub struct VaultaraConfig {
    /// Base URL of the Vaultara server
    pub base_url: String,
    /// API key for authentication
    pub api_key: Option<String>,
    /// Client ID for OAuth2 client credentials flow
    pub client_id: Option<String>,
    /// Client secret for OAuth2 client credentials flow
    pub client_secret: Option<String>,
    /// Default tenant ID
    pub tenant_id: Option<String>,
    /// Request timeout in seconds
    pub timeout_seconds: u64,
    /// Whether to verify TLS certificates
    pub verify_tls: bool,
    /// Custom user agent string
    pub user_agent: Option<String>,
}

impl VaultaraConfig {
    /// Create a new configuration with the base URL
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key: None,
            client_id: None,
            client_secret: None,
            tenant_id: None,
            timeout_seconds: 30,
            verify_tls: true,
            user_agent: None,
        }
    }

    /// Set the API key for authentication
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Set OAuth2 client credentials
    pub fn with_client_credentials(
        mut self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        self.client_id = Some(client_id.into());
        self.client_secret = Some(client_secret.into());
        self
    }

    /// Set the default tenant ID
    pub fn with_tenant(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Some(tenant_id.into());
        self
    }

    /// Set request timeout
    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = seconds;
        self
    }

    /// Disable TLS verification (not recommended for production)
    pub fn without_tls_verify(mut self) -> Self {
        self.verify_tls = false;
        self
    }

    /// Set custom user agent
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), Error> {
        if self.base_url.is_empty() {
            return Err(Error::Config("Base URL is required".to_string()));
        }

        // Parse URL to validate format
        url::Url::parse(&self.base_url)?;

        Ok(())
    }

    /// Get authorization header value
    pub fn auth_header(&self) -> Option<String> {
        self.api_key
            .as_ref()
            .map(|api_key| format!("Bearer {}", api_key))
    }

    /// Build the URL for an endpoint
    pub fn build_url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

impl Default for VaultaraConfig {
    fn default() -> Self {
        Self::new("http://localhost:8080")
    }
}

/// Builder for creating configuration from environment variables
pub struct VaultaraConfigBuilder {
    config: VaultaraConfig,
}

impl VaultaraConfigBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            config: VaultaraConfig::default(),
        }
    }

    /// Load configuration from environment variables
    ///
    /// Looks for:
    /// - `VAULTARA_URL`: Base URL
    /// - `VAULTARA_API_KEY`: API key
    /// - `VAULTARA_CLIENT_ID`: OAuth2 client ID
    /// - `VAULTARA_CLIENT_SECRET`: OAuth2 client secret
    /// - `VAULTARA_TENANT_ID`: Default tenant ID
    /// - `VAULTARA_TIMEOUT`: Request timeout in seconds
    /// - `VAULTARA_VERIFY_TLS`: Whether to verify TLS (true/false)
    pub fn from_env(mut self) -> Self {
        if let Ok(url) = std::env::var("VAULTARA_URL") {
            self.config.base_url = url.trim_end_matches('/').to_string();
        }

        if let Ok(key) = std::env::var("VAULTARA_API_KEY") {
            self.config.api_key = Some(key);
        }

        if let Ok(client_id) = std::env::var("VAULTARA_CLIENT_ID") {
            self.config.client_id = Some(client_id);
        }

        if let Ok(secret) = std::env::var("VAULTARA_CLIENT_SECRET") {
            self.config.client_secret = Some(secret);
        }

        if let Ok(tenant) = std::env::var("VAULTARA_TENANT_ID") {
            self.config.tenant_id = Some(tenant);
        }

        if let Ok(timeout) = std::env::var("VAULTARA_TIMEOUT")
            && let Ok(secs) = timeout.parse()
        {
            self.config.timeout_seconds = secs;
        }

        if let Ok(verify) = std::env::var("VAULTARA_VERIFY_TLS") {
            self.config.verify_tls = verify.to_lowercase() != "false";
        }

        self
    }

    /// Build the configuration
    pub fn build(self) -> Result<VaultaraConfig, Error> {
        self.config.validate()?;
        Ok(self.config)
    }
}

impl Default for VaultaraConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}
