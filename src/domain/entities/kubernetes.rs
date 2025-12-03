//! Service Account entity for Kubernetes integration

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Service Account entity for machine-to-machine authentication
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct ServiceAccount {
    pub id: Uuid,
    pub tenant_id: Uuid,

    /// Service account name
    pub name: String,
    pub description: Option<String>,

    /// Client credentials
    pub client_id: String,
    #[serde(skip_serializing)]
    pub client_secret_hash: String,

    /// Kubernetes-specific
    pub namespace: Option<String>,
    pub service_account_name: Option<String>,

    /// Token configuration
    pub token_lifetime_seconds: i32,
    pub allowed_scopes: Option<Vec<String>>,

    /// Status
    pub is_enabled: bool,
    pub last_used_at: Option<DateTime<Utc>>,

    /// Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl ServiceAccount {
    /// Check if service account is valid
    pub fn is_valid(&self) -> bool {
        self.is_enabled && self.deleted_at.is_none()
    }
}

/// Token Review request (Kubernetes authentication webhook)
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct TokenReviewRequest {
    /// API version
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    /// Kind (should be "TokenReview")
    pub kind: String,
    /// Spec containing the token
    pub spec: TokenReviewSpec,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct TokenReviewSpec {
    /// Bearer token to review
    pub token: String,
    /// Audiences (optional)
    pub audiences: Option<Vec<String>>,
}

/// Token Review response
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct TokenReviewResponse {
    /// API version
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    /// Kind
    pub kind: String,
    /// Status of the review
    pub status: TokenReviewStatus,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct TokenReviewStatus {
    /// Whether the token is authenticated
    pub authenticated: bool,
    /// User info if authenticated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<TokenReviewUser>,
    /// Audiences (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audiences: Option<Vec<String>>,
    /// Error message if not authenticated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct TokenReviewUser {
    /// Username
    pub username: String,
    /// UID (user ID)
    pub uid: String,
    /// Groups the user belongs to
    pub groups: Vec<String>,
    /// Extra information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<serde_json::Value>,
}

impl TokenReviewResponse {
    /// Create a successful authentication response
    pub fn authenticated(user: TokenReviewUser, audiences: Option<Vec<String>>) -> Self {
        Self {
            api_version: "authentication.k8s.io/v1".to_string(),
            kind: "TokenReview".to_string(),
            status: TokenReviewStatus {
                authenticated: true,
                user: Some(user),
                audiences,
                error: None,
            },
        }
    }

    /// Create an unauthenticated response
    pub fn unauthenticated(error: Option<String>) -> Self {
        Self {
            api_version: "authentication.k8s.io/v1".to_string(),
            kind: "TokenReview".to_string(),
            status: TokenReviewStatus {
                authenticated: false,
                user: None,
                audiences: None,
                error,
            },
        }
    }
}

/// SubjectAccessReview request (Kubernetes authorization webhook)
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct SubjectAccessReviewRequest {
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    pub kind: String,
    pub spec: SubjectAccessReviewSpec,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct SubjectAccessReviewSpec {
    /// User making the request
    pub user: Option<String>,
    /// Groups the user belongs to
    pub groups: Option<Vec<String>>,
    /// Resource attributes for the request
    #[serde(rename = "resourceAttributes")]
    pub resource_attributes: Option<ResourceAttributes>,
    /// Non-resource attributes (for non-resource URLs)
    #[serde(rename = "nonResourceAttributes")]
    pub non_resource_attributes: Option<NonResourceAttributes>,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct ResourceAttributes {
    pub namespace: Option<String>,
    pub verb: String,
    pub group: Option<String>,
    pub version: Option<String>,
    pub resource: String,
    pub subresource: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct NonResourceAttributes {
    pub path: String,
    pub verb: String,
}

/// SubjectAccessReview response
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct SubjectAccessReviewResponse {
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    pub kind: String,
    pub status: SubjectAccessReviewStatus,
}

#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo)]
pub struct SubjectAccessReviewStatus {
    /// Whether the action is allowed
    pub allowed: bool,
    /// Whether the result is denied explicitly (vs no opinion)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denied: Option<bool>,
    /// Reason for the decision
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Evaluation error (if any)
    #[serde(rename = "evaluationError", skip_serializing_if = "Option::is_none")]
    pub evaluation_error: Option<String>,
}

impl SubjectAccessReviewResponse {
    /// Create an allowed response
    pub fn allowed(reason: Option<String>) -> Self {
        Self {
            api_version: "authorization.k8s.io/v1".to_string(),
            kind: "SubjectAccessReview".to_string(),
            status: SubjectAccessReviewStatus {
                allowed: true,
                denied: None,
                reason,
                evaluation_error: None,
            },
        }
    }

    /// Create a denied response
    pub fn denied(reason: Option<String>) -> Self {
        Self {
            api_version: "authorization.k8s.io/v1".to_string(),
            kind: "SubjectAccessReview".to_string(),
            status: SubjectAccessReviewStatus {
                allowed: false,
                denied: Some(true),
                reason,
                evaluation_error: None,
            },
        }
    }

    /// Create a no-opinion response
    pub fn no_opinion() -> Self {
        Self {
            api_version: "authorization.k8s.io/v1".to_string(),
            kind: "SubjectAccessReview".to_string(),
            status: SubjectAccessReviewStatus {
                allowed: false,
                denied: None,
                reason: Some("No opinion".to_string()),
                evaluation_error: None,
            },
        }
    }
}
