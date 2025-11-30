//! Global Session entity for cross-domain session sharing

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::net::IpAddr;
use uuid::Uuid;

use super::user::MfaType;

/// Global session for cross-domain authentication
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct GlobalSession {
    pub id: Uuid,
    #[serde(skip_serializing)]
    pub session_token_hash: String,

    pub user_id: Uuid,
    pub tenant_id: Uuid,

    // Session metadata
    pub user_agent: Option<String>,
    #[sqlx(skip)]
    pub ip_address: Option<IpAddr>,
    pub device_info: serde_json::Value,

    // Cross-domain tracking
    pub allowed_domains: Option<Vec<String>>,
    pub origin_domain: Option<String>,

    // Status
    pub is_active: bool,
    pub last_activity_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,

    // MFA verification
    pub mfa_verified: bool,
    pub mfa_verified_at: Option<DateTime<Utc>>,
    pub mfa_method: Option<MfaType>,

    pub created_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

impl GlobalSession {
    /// Check if session is valid
    pub fn is_valid(&self) -> bool {
        self.is_active && self.expires_at > Utc::now()
    }

    /// Check if domain is allowed
    pub fn is_domain_allowed(&self, domain: &str) -> bool {
        if let Some(allowed) = &self.allowed_domains {
            if allowed.is_empty() {
                return true; // Empty means all domains allowed
            }
            allowed.iter().any(|d| Self::domain_matches(d, domain))
        } else {
            true // Null means all domains allowed
        }
    }

    /// Check if domain matches pattern
    fn domain_matches(pattern: &str, domain: &str) -> bool {
        if pattern.starts_with("*.") {
            let suffix = &pattern[1..];
            domain.ends_with(suffix) || domain == &pattern[2..]
        } else {
            pattern == domain
        }
    }

    /// Check if MFA is verified
    pub fn requires_mfa_verification(&self, require_mfa: bool) -> bool {
        require_mfa && !self.mfa_verified
    }
}

/// Domain session token for one-time cross-domain authentication
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct DomainSessionToken {
    pub id: Uuid,
    pub global_session_id: Uuid,

    #[serde(skip_serializing)]
    pub token_hash: String,
    pub target_domain: String,

    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,

    pub created_at: DateTime<Utc>,
}

impl DomainSessionToken {
    /// Check if token is valid
    pub fn is_valid(&self) -> bool {
        self.used_at.is_none() && self.expires_at > Utc::now()
    }
}

/// Session validation result
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct SessionValidation {
    pub is_valid: bool,
    pub user_id: Option<Uuid>,
    pub tenant_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub mfa_verified: bool,
    pub requires_mfa: bool,
    pub error: Option<String>,
}

impl SessionValidation {
    pub fn valid(session: &GlobalSession) -> Self {
        Self {
            is_valid: true,
            user_id: Some(session.user_id),
            tenant_id: Some(session.tenant_id),
            session_id: Some(session.id),
            mfa_verified: session.mfa_verified,
            requires_mfa: false,
            error: None,
        }
    }

    pub fn invalid(error: &str) -> Self {
        Self {
            is_valid: false,
            user_id: None,
            tenant_id: None,
            session_id: None,
            mfa_verified: false,
            requires_mfa: false,
            error: Some(error.to_string()),
        }
    }

    pub fn requires_mfa(session: &GlobalSession) -> Self {
        Self {
            is_valid: false,
            user_id: Some(session.user_id),
            tenant_id: Some(session.tenant_id),
            session_id: Some(session.id),
            mfa_verified: false,
            requires_mfa: true,
            error: Some("MFA verification required".to_string()),
        }
    }
}
