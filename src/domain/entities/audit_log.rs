//! Audit log entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use std::net::IpAddr;
use uuid::Uuid;

/// Audit action enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "audit_action", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Create,
    Update,
    Delete,
    Login,
    Logout,
    TokenIssued,
    TokenRevoked,
    PasswordChange,
    MfaEnabled,
    MfaDisabled,
}

/// Audit log entity (immutable)
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub tenant_id: Uuid,

    // Actor
    pub actor_id: Option<Uuid>,
    pub actor_type: String,
    #[sqlx(skip)]
    pub actor_ip: Option<IpAddr>,
    pub actor_user_agent: Option<String>,

    // Action
    pub action: AuditAction,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,

    // Details
    pub description: Option<String>,
    pub old_value: Option<serde_json::Value>,
    pub new_value: Option<serde_json::Value>,
    pub metadata: serde_json::Value,

    // Timestamp
    pub created_at: DateTime<Utc>,
}
