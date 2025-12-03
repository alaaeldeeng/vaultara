//! Vaultara client implementation for Node.js

use napi::bindgen_prelude::*;
use napi_derive::napi;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};
use serde::Serialize;
use std::collections::HashMap;
use std::time::Duration;

use crate::{
    BatchPermissionResponse, PermissionCheck, SessionValidation, TokenValidation, UserInfo,
    VaultaraConfig,
};

/// Vaultara client for Node.js
#[napi]
pub struct VaultaraClient {
    client: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
}

#[napi]
impl VaultaraClient {
    /// Create a new Vaultara client
    #[napi(constructor)]
    pub fn new(config: VaultaraConfig) -> Result<Self> {
        let timeout = config.timeout_ms.unwrap_or(30000) as u64;

        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(timeout))
            .build()
            .map_err(|e| Error::from_reason(format!("Failed to create HTTP client: {}", e)))?;

        Ok(Self {
            client,
            base_url: config.base_url.trim_end_matches('/').to_string(),
            api_key: config.api_key,
        })
    }

    /// Validate an access token
    #[napi]
    pub async fn validate_token(&self, token: String) -> Result<TokenValidation> {
        let url = format!("{}/api/v1/integration/validate", self.base_url);

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        if let Some(api_key) = &self.api_key {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", api_key))
                    .map_err(|e| Error::from_reason(e.to_string()))?,
            );
        }

        #[derive(Serialize)]
        struct ValidateRequest {
            token: String,
        }

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&ValidateRequest { token })
            .send()
            .await
            .map_err(|e| Error::from_reason(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            return Ok(TokenValidation {
                valid: false,
                user_id: None,
                username: None,
                email: None,
                tenant_id: None,
                expires_at: None,
                scopes: vec![],
                roles: vec![],
                error: Some(format!("HTTP {}", response.status())),
            });
        }

        response
            .json::<TokenValidation>()
            .await
            .map_err(|e| Error::from_reason(format!("Failed to parse response: {}", e)))
    }

    /// Check a single permission
    #[napi]
    pub async fn check_permission(
        &self,
        tenant_id: String,
        user_id: String,
        resource: String,
        action: String,
    ) -> Result<PermissionCheck> {
        let url = format!(
            "{}/api/v1/tenants/{}/integration/check-permission",
            self.base_url, tenant_id
        );

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        if let Some(api_key) = &self.api_key {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", api_key))
                    .map_err(|e| Error::from_reason(e.to_string()))?,
            );
        }

        #[derive(Serialize)]
        struct CheckRequest {
            user_id: String,
            resource: String,
            action: String,
        }

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&CheckRequest {
                user_id,
                resource,
                action,
            })
            .send()
            .await
            .map_err(|e| Error::from_reason(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            return Ok(PermissionCheck {
                allowed: false,
                reason: Some(format!("HTTP {}", response.status())),
                policy: None,
            });
        }

        response
            .json::<PermissionCheck>()
            .await
            .map_err(|e| Error::from_reason(format!("Failed to parse response: {}", e)))
    }

    /// Check multiple permissions at once
    #[napi]
    pub async fn check_permissions(
        &self,
        tenant_id: String,
        user_id: String,
        permissions: Vec<HashMap<String, String>>,
    ) -> Result<BatchPermissionResponse> {
        let url = format!(
            "{}/api/v1/tenants/{}/integration/check-permissions",
            self.base_url, tenant_id
        );

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        if let Some(api_key) = &self.api_key {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", api_key))
                    .map_err(|e| Error::from_reason(e.to_string()))?,
            );
        }

        #[derive(Serialize)]
        struct PermItem {
            resource: String,
            action: String,
        }

        #[derive(Serialize)]
        struct BatchRequest {
            user_id: String,
            permissions: Vec<PermItem>,
        }

        let perms: Vec<PermItem> = permissions
            .into_iter()
            .filter_map(|p| {
                Some(PermItem {
                    resource: p.get("resource")?.clone(),
                    action: p.get("action")?.clone(),
                })
            })
            .collect();

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&BatchRequest {
                user_id,
                permissions: perms,
            })
            .send()
            .await
            .map_err(|e| Error::from_reason(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            return Ok(BatchPermissionResponse {
                results: vec![],
                all_allowed: false,
            });
        }

        response
            .json::<BatchPermissionResponse>()
            .await
            .map_err(|e| Error::from_reason(format!("Failed to parse response: {}", e)))
    }

    /// Get user information
    #[napi]
    pub async fn get_user(&self, tenant_id: String, user_id: String) -> Result<UserInfo> {
        let url = format!(
            "{}/api/v1/tenants/{}/integration/users/{}",
            self.base_url, tenant_id, user_id
        );

        let mut headers = HeaderMap::new();
        if let Some(api_key) = &self.api_key {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {}", api_key))
                    .map_err(|e| Error::from_reason(e.to_string()))?,
            );
        }

        let response = self
            .client
            .get(&url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| Error::from_reason(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            return Err(Error::from_reason(format!("HTTP {}", response.status())));
        }

        response
            .json::<UserInfo>()
            .await
            .map_err(|e| Error::from_reason(format!("Failed to parse response: {}", e)))
    }

    /// Validate a session
    #[napi]
    pub async fn validate_session(&self, token: String) -> Result<SessionValidation> {
        let url = format!("{}/api/v1/integration/session/validate", self.base_url);

        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", token))
                .map_err(|e| Error::from_reason(e.to_string()))?,
        );
        if let Some(api_key) = &self.api_key {
            headers.insert(
                "X-API-Key",
                HeaderValue::from_str(api_key).map_err(|e| Error::from_reason(e.to_string()))?,
            );
        }

        let response = self
            .client
            .get(&url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| Error::from_reason(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            return Ok(SessionValidation {
                valid: false,
                session_id: None,
                user_id: None,
                username: None,
                tenant_id: None,
                expires_at: None,
                error: Some(format!("HTTP {}", response.status())),
            });
        }

        response
            .json::<SessionValidation>()
            .await
            .map_err(|e| Error::from_reason(format!("Failed to parse response: {}", e)))
    }
}
