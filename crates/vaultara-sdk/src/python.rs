//! Python bindings for Vaultara SDK using PyO3
//!
//! This module provides Python bindings for the Vaultara SDK.
//!
//! # Usage from Python
//!
//! ```python
//! from vaultara_sdk import VaultaraClient
//!
//! # Create client
//! client = VaultaraClient("http://localhost:8080", api_key="your-api-key")
//!
//! # Validate token
//! result = client.validate_token("user-token")
//! if result.valid:
//!     print(f"User: {result.username}")
//!
//! # Check permission
//! allowed = client.check_permission("tenant-id", "user-id", "orders", "create")
//! ```

use pyo3::prelude::*;

use std::collections::HashMap;

/// Python wrapper for TokenValidation
#[pyclass(name = "TokenValidation")]
pub struct PyTokenValidation {
    #[pyo3(get)]
    pub valid: bool,
    #[pyo3(get)]
    pub user_id: Option<String>,
    #[pyo3(get)]
    pub tenant_id: Option<String>,
    #[pyo3(get)]
    pub username: Option<String>,
    #[pyo3(get)]
    pub email: Option<String>,
    #[pyo3(get)]
    pub roles: Vec<String>,
    #[pyo3(get)]
    pub permissions: Vec<String>,
    #[pyo3(get)]
    pub scopes: Vec<String>,
    #[pyo3(get)]
    pub expires_at: Option<i64>,
    #[pyo3(get)]
    pub error: Option<String>,
}

impl From<crate::types::TokenValidation> for PyTokenValidation {
    fn from(v: crate::types::TokenValidation) -> Self {
        Self {
            valid: v.valid,
            user_id: v.user_id.map(|u| u.to_string()),
            tenant_id: v.tenant_id.map(|u| u.to_string()),
            username: v.username,
            email: v.email,
            roles: v.roles,
            permissions: v.permissions,
            scopes: v.scopes,
            expires_at: v.expires_at,
            error: v.error,
        }
    }
}

/// Python wrapper for PermissionCheck
#[pyclass(name = "PermissionCheck")]
pub struct PyPermissionCheck {
    #[pyo3(get)]
    pub allowed: bool,
    #[pyo3(get)]
    pub reason: Option<String>,
    #[pyo3(get)]
    pub matched_policy: Option<String>,
}

impl From<crate::types::PermissionCheck> for PyPermissionCheck {
    fn from(v: crate::types::PermissionCheck) -> Self {
        Self {
            allowed: v.allowed,
            reason: v.reason,
            matched_policy: v.matched_policy,
        }
    }
}

/// Python wrapper for UserInfo
#[pyclass(name = "UserInfo")]
pub struct PyUserInfo {
    #[pyo3(get)]
    pub id: String,
    #[pyo3(get)]
    pub tenant_id: String,
    #[pyo3(get)]
    pub username: String,
    #[pyo3(get)]
    pub email: String,
    #[pyo3(get)]
    pub email_verified: bool,
    #[pyo3(get)]
    pub first_name: Option<String>,
    #[pyo3(get)]
    pub last_name: Option<String>,
    #[pyo3(get)]
    pub display_name: Option<String>,
    #[pyo3(get)]
    pub locale: Option<String>,
    #[pyo3(get)]
    pub timezone: Option<String>,
    #[pyo3(get)]
    pub permissions: Vec<String>,
}

impl From<crate::types::UserInfo> for PyUserInfo {
    fn from(v: crate::types::UserInfo) -> Self {
        Self {
            id: v.id.to_string(),
            tenant_id: v.tenant_id.to_string(),
            username: v.username,
            email: v.email,
            email_verified: v.email_verified,
            first_name: v.first_name,
            last_name: v.last_name,
            display_name: v.display_name,
            locale: v.locale,
            timezone: v.timezone,
            permissions: v.permissions,
        }
    }
}

/// Python Vaultara client
#[pyclass(name = "VaultaraClient")]
pub struct PyVaultaraClient {
    client: crate::VaultaraClient,
    runtime: tokio::runtime::Runtime,
}

#[pymethods]
impl PyVaultaraClient {
    /// Create a new Vaultara client
    ///
    /// Args:
    ///     base_url: Base URL of the Vaultara server
    ///     api_key: Optional API key for authentication
    ///     tenant_id: Optional default tenant ID
    ///     timeout: Optional request timeout in seconds (default: 30)
    #[new]
    #[pyo3(signature = (base_url, api_key=None, tenant_id=None, timeout=None))]
    pub fn new(
        base_url: &str,
        api_key: Option<&str>,
        tenant_id: Option<&str>,
        timeout: Option<u64>,
    ) -> PyResult<Self> {
        let mut config = crate::VaultaraConfig::new(base_url);

        if let Some(key) = api_key {
            config = config.with_api_key(key);
        }

        if let Some(tenant) = tenant_id {
            config = config.with_tenant(tenant);
        }

        if let Some(t) = timeout {
            config = config.with_timeout(t);
        }

        let client = crate::VaultaraClient::new(config)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        let runtime = tokio::runtime::Runtime::new()
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(Self { client, runtime })
    }

    /// Create a client from environment variables
    #[staticmethod]
    pub fn from_env() -> PyResult<Self> {
        let client = crate::VaultaraClient::from_env()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        let runtime = tokio::runtime::Runtime::new()
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

        Ok(Self { client, runtime })
    }

    /// Validate an access token
    pub fn validate_token(&self, token: &str) -> PyResult<PyTokenValidation> {
        self.runtime
            .block_on(self.client.validate_token(token))
            .map(|v| v.into())
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Validate a token with required scopes
    #[pyo3(signature = (token, required_scopes=None, required_permissions=None))]
    pub fn validate_token_with_requirements(
        &self,
        token: &str,
        required_scopes: Option<Vec<String>>,
        required_permissions: Option<Vec<String>>,
    ) -> PyResult<PyTokenValidation> {
        self.runtime
            .block_on(self.client.validate_token_with_requirements(
                token,
                required_scopes,
                required_permissions,
            ))
            .map(|v| v.into())
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Check if a user has a specific permission
    pub fn check_permission(
        &self,
        tenant_id: &str,
        user_id: &str,
        resource: &str,
        action: &str,
    ) -> PyResult<bool> {
        self.runtime
            .block_on(
                self.client
                    .check_permission(tenant_id, user_id, resource, action),
            )
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Check permission with detailed result
    #[pyo3(signature = (tenant_id, user_id, resource, action, context=None))]
    pub fn check_permission_detailed(
        &self,
        tenant_id: &str,
        user_id: &str,
        resource: &str,
        action: &str,
        context: Option<HashMap<String, String>>,
    ) -> PyResult<PyPermissionCheck> {
        let ctx = context.map(|c| serde_json::json!(c));

        self.runtime
            .block_on(
                self.client
                    .check_permission_detailed(tenant_id, user_id, resource, action, ctx),
            )
            .map(|v| v.into())
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Check multiple permissions at once
    pub fn batch_check_permissions(
        &self,
        tenant_id: &str,
        user_id: &str,
        checks: Vec<(String, String)>, // (resource, action) pairs
    ) -> PyResult<Vec<(String, String, bool)>> {
        let check_list: Vec<crate::types::PermissionToCheck> = checks
            .into_iter()
            .map(|(r, a)| crate::types::PermissionToCheck::new(r, a))
            .collect();

        self.runtime
            .block_on(
                self.client
                    .batch_check_permissions(tenant_id, user_id, check_list),
            )
            .map(|r| {
                r.results
                    .into_iter()
                    .map(|p| (p.resource, p.action, p.allowed))
                    .collect()
            })
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Get user information
    pub fn get_user(&self, tenant_id: &str, user_id: &str) -> PyResult<PyUserInfo> {
        self.runtime
            .block_on(self.client.get_user(tenant_id, user_id))
            .map(|v| v.into())
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Quick check if token is valid
    pub fn is_token_valid(&self, token: &str) -> bool {
        self.runtime.block_on(self.client.is_token_valid(token))
    }

    /// Check if user has any of the specified permissions
    pub fn has_any_permission(
        &self,
        tenant_id: &str,
        user_id: &str,
        permissions: Vec<(String, String)>,
    ) -> PyResult<bool> {
        let perms: Vec<(&str, &str)> = permissions
            .iter()
            .map(|(r, a)| (r.as_str(), a.as_str()))
            .collect();

        self.runtime
            .block_on(self.client.has_any_permission(tenant_id, user_id, &perms))
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }

    /// Check if user has all of the specified permissions
    pub fn has_all_permissions(
        &self,
        tenant_id: &str,
        user_id: &str,
        permissions: Vec<(String, String)>,
    ) -> PyResult<bool> {
        let perms: Vec<(&str, &str)> = permissions
            .iter()
            .map(|(r, a)| (r.as_str(), a.as_str()))
            .collect();

        self.runtime
            .block_on(self.client.has_all_permissions(tenant_id, user_id, &perms))
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))
    }
}

/// Python module initialization
#[pymodule]
fn vaultara(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyVaultaraClient>()?;
    m.add_class::<PyTokenValidation>()?;
    m.add_class::<PyPermissionCheck>()?;
    m.add_class::<PyUserInfo>()?;
    Ok(())
}
