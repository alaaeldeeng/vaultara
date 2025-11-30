//! ABAC Policy entity

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use uuid::Uuid;

/// Policy effect enum
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "policy_effect", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum PolicyEffect {
    Allow,
    Deny,
}

impl Default for PolicyEffect {
    fn default() -> Self {
        Self::Allow
    }
}

/// Policy status enum
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, Type, PartialEq, Eq)]
#[sqlx(type_name = "policy_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum PolicyStatus {
    Active,
    Inactive,
    Testing,
}

impl Default for PolicyStatus {
    fn default() -> Self {
        Self::Active
    }
}

/// ABAC Policy entity
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, FromRow)]
pub struct AbacPolicy {
    pub id: Uuid,
    pub tenant_id: Uuid,

    // Policy info
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,

    // Policy definition
    pub effect: PolicyEffect,
    pub priority: i32,

    // Resource matching
    pub resource_pattern: String,
    pub actions: Vec<String>,

    // Conditions
    pub conditions: serde_json::Value,

    // Status
    pub status: PolicyStatus,

    // Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl AbacPolicy {
    /// Check if policy is active
    pub fn is_active(&self) -> bool {
        self.status == PolicyStatus::Active && self.deleted_at.is_none()
    }

    /// Check if resource matches the pattern
    pub fn matches_resource(&self, resource: &str) -> bool {
        let pattern = &self.resource_pattern;

        if pattern == "*" {
            return true;
        }

        if pattern.ends_with("/*") {
            let prefix = &pattern[..pattern.len() - 1];
            return resource.starts_with(prefix);
        }

        if pattern.ends_with(":*") {
            let prefix = &pattern[..pattern.len() - 1];
            return resource.starts_with(prefix);
        }

        pattern == resource
    }

    /// Check if action is allowed by this policy
    pub fn matches_action(&self, action: &str) -> bool {
        self.actions.is_empty()
            || self.actions.contains(&action.to_string())
            || self.actions.contains(&"*".to_string())
    }
}

/// Policy evaluation context
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct PolicyContext {
    pub subject: SubjectContext,
    pub resource: ResourceContext,
    pub action: String,
    pub environment: EnvironmentContext,
}

/// Subject (user/client) context
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct SubjectContext {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub roles: Vec<String>,
    pub groups: Vec<String>,
    pub permissions: Vec<String>,
    pub attributes: serde_json::Value,
}

/// Resource context
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct ResourceContext {
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub owner_id: Option<Uuid>,
    pub tenant_id: Option<Uuid>,
    pub attributes: serde_json::Value,
}

/// Environment context
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct EnvironmentContext {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub time: DateTime<Utc>,
    pub attributes: serde_json::Value,
}

impl Default for EnvironmentContext {
    fn default() -> Self {
        Self {
            ip_address: None,
            user_agent: None,
            time: Utc::now(),
            attributes: serde_json::json!({}),
        }
    }
}

/// Policy evaluation result
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct PolicyEvaluationResult {
    pub allowed: bool,
    pub effect: PolicyEffect,
    pub matched_policies: Vec<MatchedPolicy>,
    pub reason: Option<String>,
}

/// Matched policy info
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct MatchedPolicy {
    pub policy_id: Uuid,
    pub policy_name: String,
    pub effect: PolicyEffect,
    pub priority: i32,
}

impl PolicyEvaluationResult {
    pub fn allowed() -> Self {
        Self {
            allowed: true,
            effect: PolicyEffect::Allow,
            matched_policies: vec![],
            reason: None,
        }
    }

    pub fn denied(reason: &str) -> Self {
        Self {
            allowed: false,
            effect: PolicyEffect::Deny,
            matched_policies: vec![],
            reason: Some(reason.to_string()),
        }
    }

    pub fn default_deny() -> Self {
        Self {
            allowed: false,
            effect: PolicyEffect::Deny,
            matched_policies: vec![],
            reason: Some("No matching policy found (default deny)".to_string()),
        }
    }
}

/// Condition operators for policy evaluation
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOperator {
    Equals,
    NotEquals,
    In,
    NotIn,
    Contains,
    StartsWith,
    EndsWith,
    GreaterThan,
    LessThan,
    GreaterThanOrEquals,
    LessThanOrEquals,
    Between,
    InCidr,
    Matches, // regex
}

/// Parsed condition
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct Condition {
    pub field: String,
    pub operator: ConditionOperator,
    pub value: serde_json::Value,
}
