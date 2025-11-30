//! License service for tenant license management

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::domain::entities::{License, LicenseStatus, LicenseTier};
use crate::domain::services::password_service::{
    generate_secure_token, hash_password, verify_password,
};
use crate::dto::response::ApiError;
use crate::infrastructure::database::Database;

/// License service
pub struct LicenseService {
    db: Database,
}

impl LicenseService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Generate a new license key
    pub fn generate_license_key(tier: &LicenseTier) -> String {
        let prefix = match tier {
            LicenseTier::Free => "VF",
            LicenseTier::Starter => "VS",
            LicenseTier::Professional => "VP",
            LicenseTier::Enterprise => "VE",
            LicenseTier::Founder => "VX",
        };

        let token = generate_secure_token(16);
        format!(
            "{}-{}-{}-{}",
            prefix,
            &token[..4],
            &token[4..8],
            &token[8..12]
        )
    }

    /// Validate a license key format
    pub fn validate_license_key_format(key: &str) -> bool {
        let parts: Vec<&str> = key.split('-').collect();
        if parts.len() != 4 {
            return false;
        }

        let valid_prefixes = ["VF", "VS", "VP", "VE", "VX"];
        if !valid_prefixes.contains(&parts[0]) {
            return false;
        }

        // Check segment lengths
        parts[1].len() == 4 && parts[2].len() == 4 && parts[3].len() == 4
    }

    /// Get tier from license key prefix
    pub fn tier_from_key(key: &str) -> Option<LicenseTier> {
        let prefix = key.split('-').next()?;
        match prefix {
            "VF" => Some(LicenseTier::Free),
            "VS" => Some(LicenseTier::Starter),
            "VP" => Some(LicenseTier::Professional),
            "VE" => Some(LicenseTier::Enterprise),
            "VX" => Some(LicenseTier::Founder),
            _ => None,
        }
    }

    /// Create license for tenant
    pub async fn create_license(
        &self,
        tenant_id: Uuid,
        license_key: &str,
        is_founder: bool,
        founder_secret: Option<&str>,
    ) -> Result<License, ApiError> {
        if !Self::validate_license_key_format(license_key) {
            return Err(ApiError::bad_request("Invalid license key format"));
        }

        let tier = Self::tier_from_key(license_key)
            .ok_or_else(|| ApiError::bad_request("Invalid license key prefix"))?;

        let (max_users, max_groups, max_clients, max_idps) = License::default_limits(&tier);
        let features = License::default_features(&tier);

        let founder_hash = if is_founder && founder_secret.is_some() {
            Some(hash_password(founder_secret.unwrap())?)
        } else {
            None
        };

        // Calculate validity period based on tier
        let valid_until = match tier {
            LicenseTier::Free => None,    // Free never expires
            LicenseTier::Founder => None, // Founder never expires
            _ => Some(Utc::now() + Duration::days(365)),
        };

        self.db
            .create_license(
                tenant_id,
                license_key,
                tier,
                max_users,
                max_groups,
                max_clients,
                max_idps,
                serde_json::to_value(&features).unwrap_or_default(),
                valid_until,
                is_founder,
                founder_hash.as_deref(),
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }

    /// Verify founder access
    pub async fn verify_founder_access(
        &self,
        license: &License,
        secret: &str,
    ) -> Result<bool, ApiError> {
        if !license.is_founder {
            return Ok(false);
        }

        if let Some(hash) = &license.founder_secret_hash {
            verify_password(secret, hash)
        } else {
            Ok(false)
        }
    }

    /// Check if tenant can perform action based on license
    pub async fn check_license_limits(
        &self,
        tenant_id: Uuid,
        resource: &str,
        current_count: i64,
    ) -> Result<bool, ApiError> {
        let license = self
            .db
            .get_license_by_tenant(tenant_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        let license = match license {
            Some(l) => l,
            None => return Ok(true), // No license = allow (free tier defaults)
        };

        if !license.is_valid() {
            return Err(ApiError::forbidden("License is not valid"));
        }

        let limit = match resource {
            "users" => license.max_users,
            "groups" => license.max_groups,
            "oauth_clients" => license.max_oauth_clients,
            "identity_providers" => license.max_identity_providers,
            _ => return Ok(true),
        };

        if let Some(max) = limit {
            if current_count >= max as i64 {
                return Err(ApiError::forbidden(format!(
                    "License limit reached for {}: {} / {}",
                    resource, current_count, max
                )));
            }
        }

        Ok(true)
    }

    /// Check if feature is enabled by license
    pub async fn check_feature(&self, tenant_id: Uuid, feature: &str) -> Result<bool, ApiError> {
        let license = self
            .db
            .get_license_by_tenant(tenant_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        let license = match license {
            Some(l) => l,
            None => return Ok(false), // No license = feature not available
        };

        if !license.is_valid() {
            return Err(ApiError::forbidden("License is not valid"));
        }

        Ok(license.has_feature(feature))
    }

    /// Upgrade license tier
    pub async fn upgrade_license(
        &self,
        tenant_id: Uuid,
        new_key: &str,
    ) -> Result<License, ApiError> {
        let existing = self
            .db
            .get_license_by_tenant(tenant_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        if let Some(existing) = existing {
            // Revoke old license
            self.db
                .update_license_status(existing.id, LicenseStatus::Cancelled)
                .await
                .map_err(|e| ApiError::internal(e.to_string()))?;
        }

        self.create_license(tenant_id, new_key, false, None).await
    }
}
