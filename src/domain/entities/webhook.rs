//! Webhook entity for event notifications

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

/// Webhook status enum
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Type, PartialEq, Eq)]
#[sqlx(type_name = "webhook_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum WebhookStatus {
    Active,
    #[default]
    Inactive,
    Failing,
    Disabled,
}

/// Webhook entity for event notifications
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct Webhook {
    pub id: Uuid,
    pub tenant_id: Uuid,

    /// Webhook name
    pub name: String,
    pub description: Option<String>,

    /// Target URL
    pub url: String,

    /// Secret for signing payloads (hashed)
    #[serde(skip_serializing)]
    pub secret_hash: Option<String>,

    /// Custom auth header value
    #[serde(skip_serializing)]
    pub auth_header: Option<String>,

    /// Events that trigger this webhook
    pub events: Option<Vec<String>>,

    /// Filter expression (optional)
    pub filter_expression: Option<String>,

    /// Status
    pub status: WebhookStatus,

    /// Retry configuration
    pub max_retries: i32,
    pub retry_delay_seconds: i32,
    pub timeout_seconds: i32,

    /// Metrics
    pub success_count: i64,
    pub failure_count: i64,
    pub last_triggered_at: Option<DateTime<Utc>>,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,

    /// Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl Webhook {
    /// Check if webhook should trigger for an event
    pub fn should_trigger(&self, event: &str) -> bool {
        if self.status != WebhookStatus::Active || self.deleted_at.is_some() {
            return false;
        }

        match &self.events {
            Some(events) if !events.is_empty() => events
                .iter()
                .any(|e| e == event || e == "*" || event.starts_with(e)),
            _ => true, // No filter = all events
        }
    }
}

/// Webhook delivery record
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, FromRow)]
pub struct WebhookDelivery {
    pub id: Uuid,
    pub webhook_id: Uuid,

    /// Event info
    pub event_type: String,
    pub event_id: Uuid,
    pub payload: serde_json::Value,

    /// Attempt info
    pub attempt_number: i32,

    /// Request/Response
    pub request_headers: serde_json::Value,
    pub response_status: Option<i32>,
    pub response_headers: serde_json::Value,
    pub response_body: Option<String>,

    /// Timing
    pub sent_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i32>,

    /// Result
    pub success: bool,
    pub error_message: Option<String>,

    /// Next retry
    pub next_retry_at: Option<DateTime<Utc>>,
}

/// Webhook event payload
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct WebhookEventPayload {
    /// Event ID (unique)
    pub id: Uuid,
    /// Event type
    pub event: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Actor (user/service that caused the event)
    pub actor: Option<WebhookActor>,
    /// Event data
    pub data: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct WebhookActor {
    pub id: Uuid,
    pub r#type: String, // "user", "service_account", "system"
    pub name: Option<String>,
}

impl WebhookEventPayload {
    /// Create a new webhook event
    pub fn new(
        event: &str,
        tenant_id: Uuid,
        actor: Option<WebhookActor>,
        data: serde_json::Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            event: event.to_string(),
            timestamp: Utc::now(),
            tenant_id,
            actor,
            data,
        }
    }
}

/// Known webhook events
pub mod events {
    // User events
    pub const USER_CREATED: &str = "user.created";
    pub const USER_UPDATED: &str = "user.updated";
    pub const USER_DELETED: &str = "user.deleted";
    pub const USER_LOGIN: &str = "user.login";
    pub const USER_LOGOUT: &str = "user.logout";
    pub const USER_PASSWORD_CHANGED: &str = "user.password_changed";
    pub const USER_MFA_ENABLED: &str = "user.mfa_enabled";
    pub const USER_MFA_DISABLED: &str = "user.mfa_disabled";

    // Session events
    pub const SESSION_CREATED: &str = "session.created";
    pub const SESSION_ENDED: &str = "session.ended";
    pub const SESSION_EXPIRED: &str = "session.expired";

    // Role events
    pub const ROLE_CREATED: &str = "role.created";
    pub const ROLE_UPDATED: &str = "role.updated";
    pub const ROLE_DELETED: &str = "role.deleted";
    pub const ROLE_ASSIGNED: &str = "role.assigned";
    pub const ROLE_REVOKED: &str = "role.revoked";

    // Group events
    pub const GROUP_CREATED: &str = "group.created";
    pub const GROUP_UPDATED: &str = "group.updated";
    pub const GROUP_DELETED: &str = "group.deleted";
    pub const GROUP_MEMBER_ADDED: &str = "group.member_added";
    pub const GROUP_MEMBER_REMOVED: &str = "group.member_removed";

    // OAuth events
    pub const TOKEN_ISSUED: &str = "token.issued";
    pub const TOKEN_REVOKED: &str = "token.revoked";
    pub const TOKEN_INTROSPECTED: &str = "token.introspected";

    // IdP events
    pub const IDP_LOGIN: &str = "idp.login";
    pub const IDP_LINKED: &str = "idp.linked";
    pub const IDP_UNLINKED: &str = "idp.unlinked";

    // Security events
    pub const SECURITY_ALERT: &str = "security.alert";
    pub const SUSPICIOUS_ACTIVITY: &str = "security.suspicious_activity";
    pub const ACCOUNT_LOCKED: &str = "security.account_locked";
    pub const ACCOUNT_UNLOCKED: &str = "security.account_unlocked";
}
