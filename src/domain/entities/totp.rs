//! TOTP (Time-based One-Time Password) entity

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// TOTP secret
#[derive(Debug, Clone, Serialize, OperationIo, JsonSchema, Deserialize, FromRow)]
pub struct TotpSecret {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tenant_id: Uuid,

    // Secret (encrypted in DB)
    #[serde(skip_serializing)]
    pub secret_encrypted: String,

    // Settings
    pub algorithm: String,
    pub digits: i32,
    pub period: i32,

    // Backup codes
    #[serde(skip_serializing)]
    pub backup_codes_hashed: Option<Vec<String>>,
    pub backup_codes_used: i32,

    // Status
    pub is_verified: bool,
    pub verified_at: Option<DateTime<Utc>>,
    pub is_active: bool,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TotpSecret {
    /// Check if TOTP is configured and verified
    pub fn is_ready(&self) -> bool {
        self.is_active && self.is_verified
    }

    /// Get remaining backup codes count
    pub fn remaining_backup_codes(&self) -> i32 {
        self.backup_codes_hashed
            .as_ref()
            .map(|codes| codes.len() as i32)
            .unwrap_or(0)
            - self.backup_codes_used
    }
}

/// TOTP setup response
#[derive(Debug, Clone, Serialize, OperationIo, JsonSchema, Deserialize)]
pub struct TotpSetupResponse {
    pub secret: String,      // Base32 encoded secret for manual entry
    pub qr_code_uri: String, // otpauth:// URI for QR code
    pub algorithm: String,
    pub digits: i32,
    pub period: i32,
    pub backup_codes: Vec<String>, // Plain text, shown only once
}

impl TotpSetupResponse {
    /// Create new TOTP setup response
    pub fn new(
        secret: &str,
        issuer: &str,
        account_name: &str,
        algorithm: &str,
        digits: i32,
        period: i32,
        backup_codes: Vec<String>,
    ) -> Self {
        let qr_code_uri = format!(
            "otpauth://totp/{}:{}?secret={}&issuer={}&algorithm={}&digits={}&period={}",
            urlencoding::encode(issuer),
            urlencoding::encode(account_name),
            secret,
            urlencoding::encode(issuer),
            algorithm,
            digits,
            period
        );

        Self {
            secret: secret.to_string(),
            qr_code_uri,
            algorithm: algorithm.to_string(),
            digits,
            period,
            backup_codes,
        }
    }
}

/// TOTP verification request
#[derive(Debug, Clone, Serialize, OperationIo, JsonSchema, Deserialize)]
pub struct TotpVerifyRequest {
    pub code: String,
    #[serde(default)]
    pub is_backup_code: bool,
}

/// TOTP verification result
#[derive(Debug, Clone, Serialize, OperationIo, JsonSchema, Deserialize)]
pub struct TotpVerifyResult {
    pub valid: bool,
    pub used_backup_code: bool,
    pub remaining_backup_codes: Option<i32>,
    pub error: Option<String>,
}

impl TotpVerifyResult {
    pub fn success(used_backup: bool, remaining: Option<i32>) -> Self {
        Self {
            valid: true,
            used_backup_code: used_backup,
            remaining_backup_codes: remaining,
            error: None,
        }
    }

    pub fn failure(error: &str) -> Self {
        Self {
            valid: false,
            used_backup_code: false,
            remaining_backup_codes: None,
            error: Some(error.to_string()),
        }
    }
}
