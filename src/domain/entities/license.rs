//! License entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

/// License tier enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "license_tier", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum LicenseTier {
    Free,
    Starter,
    Professional,
    Enterprise,
    Founder,
}

impl Default for LicenseTier {
    fn default() -> Self {
        Self::Free
    }
}

/// License status enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "license_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum LicenseStatus {
    Active,
    Expired,
    Suspended,
    Cancelled,
}

impl Default for LicenseStatus {
    fn default() -> Self {
        Self::Active
    }
}

/// License features configuration
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Default)]
pub struct LicenseFeatures {
    pub mfa: bool,
    pub sso: bool,
    pub saml: bool,
    pub webauthn: bool,
    pub audit_retention_days: i32,
    pub custom_branding: bool,
}

/// License entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct License {
    pub id: Uuid,
    pub tenant_id: Uuid,

    pub license_key: String,
    pub tier: LicenseTier,
    pub status: LicenseStatus,

    // Limits
    pub max_users: Option<i32>,
    pub max_groups: Option<i32>,
    pub max_oauth_clients: Option<i32>,
    pub max_identity_providers: Option<i32>,

    // Features (stored as JSON)
    pub features: serde_json::Value,

    // Validity
    pub issued_at: DateTime<Utc>,
    pub valid_from: DateTime<Utc>,
    pub valid_until: Option<DateTime<Utc>>,

    // Founder bypass
    pub is_founder: bool,
    #[serde(skip_serializing)]
    pub founder_secret_hash: Option<String>,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl License {
    /// Check if license is valid
    pub fn is_valid(&self) -> bool {
        if self.status != LicenseStatus::Active {
            return false;
        }

        if self.is_founder {
            return true;
        }

        if let Some(valid_until) = self.valid_until {
            return valid_until > Utc::now();
        }

        true
    }

    /// Get parsed features
    pub fn get_features(&self) -> LicenseFeatures {
        serde_json::from_value(self.features.clone()).unwrap_or_default()
    }

    /// Check if a feature is enabled
    pub fn has_feature(&self, feature: &str) -> bool {
        if self.is_founder || self.tier == LicenseTier::Enterprise {
            return true;
        }

        let features = self.get_features();
        match feature {
            "mfa" => features.mfa,
            "sso" => features.sso,
            "saml" => features.saml,
            "webauthn" => features.webauthn,
            "custom_branding" => features.custom_branding,
            _ => false,
        }
    }

    /// Get default limits for a tier
    pub fn default_limits(tier: &LicenseTier) -> (i32, i32, i32, i32) {
        // (max_users, max_groups, max_oauth_clients, max_identity_providers)
        match tier {
            LicenseTier::Free => (10, 5, 3, 1),
            LicenseTier::Starter => (50, 20, 10, 3),
            LicenseTier::Professional => (500, 100, 50, 10),
            LicenseTier::Enterprise | LicenseTier::Founder => {
                (i32::MAX, i32::MAX, i32::MAX, i32::MAX)
            }
        }
    }

    /// Get default features for a tier
    pub fn default_features(tier: &LicenseTier) -> LicenseFeatures {
        match tier {
            LicenseTier::Free => LicenseFeatures {
                mfa: false,
                sso: false,
                saml: false,
                webauthn: false,
                audit_retention_days: 7,
                custom_branding: false,
            },
            LicenseTier::Starter => LicenseFeatures {
                mfa: true,
                sso: false,
                saml: false,
                webauthn: false,
                audit_retention_days: 30,
                custom_branding: false,
            },
            LicenseTier::Professional => LicenseFeatures {
                mfa: true,
                sso: true,
                saml: false,
                webauthn: true,
                audit_retention_days: 90,
                custom_branding: true,
            },
            LicenseTier::Enterprise | LicenseTier::Founder => LicenseFeatures {
                mfa: true,
                sso: true,
                saml: true,
                webauthn: true,
                audit_retention_days: 365,
                custom_branding: true,
            },
        }
    }
}
