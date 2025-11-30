//! Session entity

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::net::IpAddr;
use uuid::Uuid;

/// Session entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct Session {
    pub id: Uuid,
    pub session_id: String,

    pub user_id: Uuid,
    pub tenant_id: Uuid,

    // Session info
    pub user_agent: Option<String>,
    #[sqlx(skip)]
    pub ip_address: Option<IpAddr>,

    // Status
    pub is_active: bool,

    // Timestamps
    pub last_activity_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,

    pub created_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

impl Session {
    /// Check if the session is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Check if the session is valid
    pub fn is_valid(&self) -> bool {
        self.is_active && !self.is_expired()
    }
}
