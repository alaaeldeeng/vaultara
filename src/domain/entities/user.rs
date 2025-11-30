//! User entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use std::net::IpAddr;
use uuid::Uuid;

use crate::api::middleware::TenantScoped;

/// User status enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "user_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum UserStatus {
    Active,
    Inactive,
    Suspended,
    #[serde(rename = "pending_verification")]
    #[sqlx(rename = "pending_verification")]
    PendingVerification,
}

impl Default for UserStatus {
    fn default() -> Self {
        Self::PendingVerification
    }
}

/// MFA type enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "mfa_type", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum MfaType {
    Totp,
    Sms,
    Email,
    Webauthn,
}

/// User entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub tenant_id: Uuid,

    // Identity
    pub username: String,
    pub email: String,
    pub email_verified: bool,
    pub phone: Option<String>,
    pub phone_verified: bool,

    // Authentication - password hash is not serialized
    #[serde(skip_serializing)]
    pub password_hash: Option<String>,
    pub password_changed_at: Option<DateTime<Utc>>,

    // Profile
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub locale: String,
    pub timezone: String,

    // Status
    pub status: UserStatus,

    // MFA
    pub mfa_enabled: bool,
    #[serde(skip_serializing)]
    pub mfa_secret: Option<String>,
    pub mfa_type: Option<MfaType>,
    #[serde(skip_serializing)]
    pub mfa_recovery_codes: Option<Vec<String>>,

    // Metadata
    pub metadata: serde_json::Value,

    // Lockout
    pub failed_login_attempts: i32,
    pub locked_until: Option<DateTime<Utc>>,
    pub last_login_at: Option<DateTime<Utc>>,
    #[sqlx(skip)]
    pub last_login_ip: Option<IpAddr>,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl User {
    /// Check if the user is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Check if the user is active
    pub fn is_active(&self) -> bool {
        self.status == UserStatus::Active && !self.is_deleted()
    }

    /// Check if the user is locked out
    pub fn is_locked(&self) -> bool {
        if let Some(locked_until) = self.locked_until {
            locked_until > Utc::now()
        } else {
            false
        }
    }

    /// Get the user's full name
    pub fn full_name(&self) -> Option<String> {
        match (&self.first_name, &self.last_name) {
            (Some(first), Some(last)) => Some(format!("{} {}", first, last)),
            (Some(first), None) => Some(first.clone()),
            (None, Some(last)) => Some(last.clone()),
            (None, None) => None,
        }
    }
}

impl TenantScoped for User {
    fn tenant_id(&self) -> Uuid {
        self.tenant_id
    }
}
