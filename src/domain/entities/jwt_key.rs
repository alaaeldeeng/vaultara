//! JWT Key entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// JWT Key entity
#[derive(Debug, Clone, Serialize, JsonSchema, FromRow)]
pub struct JwtKey {
    pub id: Uuid,
    pub tenant_id: Uuid,

    // Key identifier
    pub kid: String,

    // Key material
    pub algorithm: String,
    #[serde(skip_serializing)]
    pub private_key: String,
    pub public_key: String,

    // Key status
    pub is_active: bool,
    pub is_current: bool,

    // Rotation
    pub expires_at: Option<DateTime<Utc>>,
    pub rotated_at: Option<DateTime<Utc>>,

    pub created_at: DateTime<Utc>,
}

/// Public JWK representation
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
#[allow(dead_code)]
pub struct Jwk {
    pub kty: String,
    pub kid: String,
    #[serde(rename = "use")]
    pub key_use: String,
    pub alg: String,
    pub n: String,
    pub e: String,
}
