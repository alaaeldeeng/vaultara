//! Setup service for first-time configuration

use uuid::Uuid;

use crate::domain::entities::{
    LicenseTier, SetupRequest, SetupResponse, SetupStatusResponse, SystemSettings,
    SystemSettingsConfig,
};
use crate::domain::services::license_service::LicenseService;
use crate::domain::services::password_service::{hash_password, verify_password};
use crate::dto::request::{CreateTenantRequest, CreateUserRequest};
use crate::dto::response::ApiError;
use crate::infrastructure::database::Database;

/// Default master tenant UUID (from initial migration)
const DEFAULT_MASTER_TENANT_ID: &str = "00000000-0000-0000-0000-000000000001";

/// Setup service for initial system configuration
pub struct SetupService {
    db: Database,
}

impl SetupService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Get current setup status
    pub async fn get_status(&self) -> Result<SetupStatusResponse, ApiError> {
        let settings = self
            .db
            .get_system_settings()
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(SetupStatusResponse {
            is_setup_complete: settings.is_setup_complete,
            installation_id: settings.installation_id,
            installed_version: settings.installed_version.clone(),
            current_version: settings.current_version.clone(),
        })
    }

    /// Check if setup is required
    pub async fn requires_setup(&self) -> Result<bool, ApiError> {
        let settings = self
            .db
            .get_system_settings()
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(!settings.is_setup_complete)
    }

    /// Perform initial setup
    pub async fn perform_setup(&self, request: SetupRequest) -> Result<SetupResponse, ApiError> {
        let settings = self
            .db
            .get_system_settings()
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        if settings.is_setup_complete {
            return Err(ApiError::bad_request("System is already configured"));
        }

        // Check founder access
        let is_founder = self.validate_founder_access(&request, &settings).await?;

        // Validate license if not founder
        let license_tier = if is_founder {
            LicenseTier::Founder
        } else if let Some(key) = &request.license_key {
            LicenseService::tier_from_key(key)
                .ok_or_else(|| ApiError::bad_request("Invalid license key"))?
        } else {
            LicenseTier::Free
        };

        // Create the first tenant
        let tenant = self
            .db
            .create_tenant(&CreateTenantRequest {
                name: request.tenant_name.clone(),
                slug: request.tenant_slug.clone(),
                display_name: request.tenant_display_name.clone(),
                description: Some("Primary tenant created during setup".to_string()),
                logo_url: None,
                primary_color: None,
                settings: None,
                password_policy: None,
                mfa_enabled: Some(false),
                mfa_required: Some(false),
            })
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Create license for tenant
        let license_key = request
            .license_key
            .clone()
            .unwrap_or_else(|| LicenseService::generate_license_key(&license_tier));

        let license_service = LicenseService::new(self.db.clone());
        license_service
            .create_license(
                tenant.id,
                &license_key,
                is_founder,
                request.founder_secret.as_deref(),
            )
            .await?;

        // Create admin user
        let admin_user = self
            .db
            .create_user(
                tenant.id,
                &CreateUserRequest {
                    username: "admin".to_string(),
                    email: request.admin_email.clone(),
                    password: Some(request.admin_password.clone()),
                    phone: None,
                    first_name: request.admin_first_name.clone(),
                    last_name: request.admin_last_name.clone(),
                    display_name: Some("Administrator".to_string()),
                    avatar_url: None,
                    locale: None,
                    timezone: None,
                    metadata: None,
                    email_verified: Some(true), // Admin is verified by default
                    phone_verified: None,
                    status: Some("active".to_string()),
                },
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Create admin role and assign to user
        let admin_role = self
            .db
            .create_system_admin_role(tenant.id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        self.db
            .assign_role_to_user(tenant.id, admin_user.id, admin_role.id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Update system settings
        let new_settings = request.settings.unwrap_or_else(|| SystemSettingsConfig {
            allow_registration: false,
            require_email_verification: true,
            default_license_tier: "free".to_string(),
            session_lifetime_hours: 24,
            global_session_lifetime_hours: 168,
        });

        // Set founder secret if provided
        let founder_hash = if is_founder && request.founder_secret.is_some() {
            Some(hash_password(request.founder_secret.as_ref().unwrap())?)
        } else {
            None
        };

        self.db
            .complete_setup(
                admin_user.id,
                serde_json::to_value(&new_settings).unwrap_or_default(),
                founder_hash.as_deref(),
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Clean up default master tenant if different from new tenant
        if tenant.slug != "master" {
            if let Ok(default_tenant_id) = Uuid::parse_str(DEFAULT_MASTER_TENANT_ID) {
                self.db.delete_tenant(default_tenant_id).await.ok(); // Ignore errors
            }
        }

        Ok(SetupResponse {
            success: true,
            tenant_id: tenant.id,
            admin_user_id: admin_user.id,
            is_founder,
            license_tier: format!("{:?}", license_tier).to_lowercase(),
            message: "Setup completed successfully".to_string(),
        })
    }

    /// Validate founder access
    async fn validate_founder_access(
        &self,
        request: &SetupRequest,
        settings: &SystemSettings,
    ) -> Result<bool, ApiError> {
        let founder_secret = match &request.founder_secret {
            Some(s) => s,
            None => return Ok(false),
        };

        if !settings.founder_enabled {
            return Ok(false);
        }

        // Check against system founder secret if configured
        if let Some(hash) = &settings.founder_secret_hash {
            return verify_password(founder_secret, hash);
        }

        // If no founder secret is configured, allow setting one during first setup
        // This requires a specific founder key format
        if founder_secret.starts_with("VAULTARA-FOUNDER-") && founder_secret.len() >= 32 {
            return Ok(true);
        }

        Ok(false)
    }

    /// Update system settings
    pub async fn update_settings(&self, settings: SystemSettingsConfig) -> Result<(), ApiError> {
        self.db
            .update_system_settings(serde_json::to_value(&settings).unwrap_or_default())
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }

    /// Enable/disable founder access
    pub async fn set_founder_enabled(
        &self,
        enabled: bool,
        secret: Option<&str>,
    ) -> Result<(), ApiError> {
        let founder_hash = if let Some(s) = secret {
            Some(hash_password(s)?)
        } else {
            None
        };

        self.db
            .set_founder_access(enabled, founder_hash.as_deref())
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }
}
