//! Kubernetes integration handlers
//!
//! Provides webhook endpoints for Kubernetes authentication and authorization.
//! These endpoints implement the Kubernetes authentication webhook protocol.

use aide::axum::IntoApiResponse;
use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::api::AppState;
use crate::domain::entities::{
    SubjectAccessReviewRequest, SubjectAccessReviewResponse, TokenReviewRequest,
    TokenReviewResponse, TokenReviewUser,
};
use crate::dto::response::ApiError;

// ============================================
// TOKEN REVIEW (AUTHENTICATION)
// ============================================

/// Kubernetes TokenReview webhook endpoint
///
/// This endpoint validates tokens for Kubernetes authentication.
/// It follows the Kubernetes authentication webhook protocol.
///
/// # Kubernetes Configuration
/// ```yaml
/// apiVersion: v1
/// kind: Config
/// clusters:
///   - name: vaultara
///     cluster:
///       server: https://vaultara.example.com/api/v1/k8s/tokenreview
/// users:
///   - name: vaultara
///     user:
///       token: <api-key>
/// contexts:
///   - name: webhook
///     context:
///       cluster: vaultara
///       user: vaultara
/// current-context: webhook
/// ```
///
/// # Example Request
/// ```json
/// {
///   "apiVersion": "authentication.k8s.io/v1",
///   "kind": "TokenReview",
///   "spec": {
///     "token": "Bearer eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9..."
///   }
/// }
/// ```
pub async fn token_review(
    State(state): State<AppState>,
    Json(request): Json<TokenReviewRequest>,
) -> impl IntoApiResponse {
    // Validate request
    if request.kind != "TokenReview" {
        return (
            StatusCode::BAD_REQUEST,
            Json(TokenReviewResponse::unauthenticated(Some(
                "Invalid kind, expected TokenReview".to_string(),
            ))),
        );
    }

    // Extract token (remove Bearer prefix if present)
    let token = request
        .spec
        .token
        .strip_prefix("Bearer ")
        .unwrap_or(&request.spec.token);

    // Try to validate as JWT token first
    let oauth_service = crate::domain::services::oauth_service::OAuthService::new(
        state.db.clone(),
        state.config.clone(),
    );

    if let Ok(claims) = oauth_service.validate_access_token(token).await {
        // Get user details
        if let Ok(Some(user)) = state.db.get_user_by_id(claims.tenant_id, claims.sub).await {
            // Get user roles
            let roles = state
                .db
                .get_user_roles(claims.tenant_id, claims.sub)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|r| r.name)
                .collect::<Vec<_>>();

            // Get user groups
            let groups = state
                .db
                .get_user_groups(claims.tenant_id, claims.sub)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|g| g.name)
                .collect::<Vec<_>>();

            // Build Kubernetes-compatible groups (roles + groups)
            let mut k8s_groups = groups;
            k8s_groups.extend(roles.clone());

            let user_info = TokenReviewUser {
                username: format!("{}@{}", user.username, claims.tenant_id),
                uid: claims.sub.to_string(),
                groups: k8s_groups,
                extra: Some(serde_json::json!({
                    "vaultara.io/tenant-id": [claims.tenant_id.to_string()],
                    "vaultara.io/roles": roles,
                    "vaultara.io/email": [user.email],
                })),
            };

            return (
                StatusCode::OK,
                Json(TokenReviewResponse::authenticated(
                    user_info,
                    request.spec.audiences,
                )),
            );
        }
    }

    // Try to validate as service account token
    if let Ok(Some(sa_info)) = validate_service_account_token(&state, token).await {
        let namespace = sa_info.namespace.clone().unwrap_or_default();
        let user_info = TokenReviewUser {
            username: format!("system:serviceaccount:{}:{}", &namespace, sa_info.name),
            uid: sa_info.id.to_string(),
            groups: vec![
                "system:serviceaccounts".to_string(),
                format!("system:serviceaccounts:{}", namespace),
            ],
            extra: Some(serde_json::json!({
                "vaultara.io/tenant-id": [sa_info.tenant_id.to_string()],
                "vaultara.io/service-account": [sa_info.name],
            })),
        };

        return (
            StatusCode::OK,
            Json(TokenReviewResponse::authenticated(
                user_info,
                request.spec.audiences,
            )),
        );
    }

    // Token is invalid
    (
        StatusCode::OK,
        Json(TokenReviewResponse::unauthenticated(Some(
            "Invalid or expired token".to_string(),
        ))),
    )
}

/// Service account info for token validation
struct ServiceAccountInfo {
    id: Uuid,
    tenant_id: Uuid,
    name: String,
    namespace: Option<String>,
}

/// Validate a service account token
async fn validate_service_account_token(
    _state: &AppState,
    _token: &str,
) -> Result<Option<ServiceAccountInfo>, ApiError> {
    // TODO: Implement service account token validation
    // This would look up the token in the database and validate it
    Ok(None)
}

// ============================================
// SUBJECT ACCESS REVIEW (AUTHORIZATION)
// ============================================

/// Kubernetes SubjectAccessReview webhook endpoint
///
/// This endpoint handles authorization decisions for Kubernetes.
/// It follows the Kubernetes authorization webhook protocol.
///
/// # Example Request
/// ```json
/// {
///   "apiVersion": "authorization.k8s.io/v1",
///   "kind": "SubjectAccessReview",
///   "spec": {
///     "user": "admin@tenant-123",
///     "groups": ["admin", "developers"],
///     "resourceAttributes": {
///       "namespace": "default",
///       "verb": "get",
///       "resource": "pods"
///     }
///   }
/// }
/// ```
pub async fn subject_access_review(
    State(state): State<AppState>,
    Json(request): Json<SubjectAccessReviewRequest>,
) -> impl IntoApiResponse {
    // Validate request
    if request.kind != "SubjectAccessReview" {
        return (
            StatusCode::BAD_REQUEST,
            Json(SubjectAccessReviewResponse::denied(Some(
                "Invalid kind, expected SubjectAccessReview".to_string(),
            ))),
        );
    }

    let spec = &request.spec;

    // Parse username to extract tenant info
    let (username, tenant_id) = match parse_k8s_username(spec.user.as_deref()) {
        Some(parsed) => parsed,
        None => {
            return (
                StatusCode::OK,
                Json(SubjectAccessReviewResponse::no_opinion()),
            );
        }
    };

    // Try to find the user
    let user = match state.db.get_user_by_username(tenant_id, &username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::OK,
                Json(SubjectAccessReviewResponse::no_opinion()),
            );
        }
        Err(_) => {
            return (
                StatusCode::OK,
                Json(SubjectAccessReviewResponse::no_opinion()),
            );
        }
    };

    // Handle resource attributes
    if let Some(resource_attrs) = &spec.resource_attributes {
        let resource = format!(
            "k8s:{}:{}",
            resource_attrs.namespace.as_deref().unwrap_or("cluster"),
            resource_attrs.resource
        );
        let action = &resource_attrs.verb;

        // Check permissions
        let permissions = state
            .db
            .get_user_permissions(tenant_id, user.id)
            .await
            .unwrap_or_default();

        let has_permission = permissions.iter().any(|p| {
            (p.resource == resource || p.resource == "k8s:*" || p.resource == "*")
                && (p.action == *action || p.action == "*")
        });

        if has_permission {
            return (
                StatusCode::OK,
                Json(SubjectAccessReviewResponse::allowed(Some(
                    "Permission granted via Vaultara RBAC".to_string(),
                ))),
            );
        }
    }

    // Handle non-resource attributes (e.g., /api, /healthz)
    if let Some(non_resource) = &spec.non_resource_attributes {
        // By default, allow non-resource requests if user is authenticated
        return (
            StatusCode::OK,
            Json(SubjectAccessReviewResponse::allowed(Some(format!(
                "Non-resource access to {} allowed",
                non_resource.path
            )))),
        );
    }

    // No matching permission found
    (
        StatusCode::OK,
        Json(SubjectAccessReviewResponse::denied(Some(
            "Permission denied".to_string(),
        ))),
    )
}

/// Parse Kubernetes username format (username@tenant-id)
fn parse_k8s_username(username: Option<&str>) -> Option<(String, Uuid)> {
    let username = username?;

    // Handle service accounts
    if username.starts_with("system:serviceaccount:") {
        // Extract tenant from namespace annotation if present
        // For now, skip service accounts
        return None;
    }

    // Parse user@tenant format
    let parts: Vec<&str> = username.rsplitn(2, '@').collect();
    if parts.len() != 2 {
        return None;
    }

    let tenant_id = Uuid::parse_str(parts[0]).ok()?;
    Some((parts[1].to_string(), tenant_id))
}

// ============================================
// HEALTH CHECK FOR K8S
// ============================================

/// Kubernetes webhook health check
///
/// Returns a simple health status for Kubernetes to verify the webhook is running.
pub async fn k8s_health() -> impl IntoApiResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "ok",
            "webhook": {
                "tokenReview": "/api/v1/k8s/tokenreview",
                "subjectAccessReview": "/api/v1/k8s/authorize"
            }
        })),
    )
}
