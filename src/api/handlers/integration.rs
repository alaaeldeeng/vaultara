//! Integration endpoints for external services
//!
//! These endpoints allow external applications to integrate with Vaultara
//! for authentication, session validation, and permission checking.

use aide::axum::IntoApiResponse;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::AppState;
use crate::dto::response::ApiError;

// ============================================
// REQUEST/RESPONSE TYPES
// ============================================

/// Token validation request
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ValidateTokenRequest {
    /// The token to validate
    pub token: String,
    /// Required scopes (optional)
    pub required_scopes: Option<Vec<String>>,
    /// Required permissions (optional)
    pub required_permissions: Option<Vec<String>>,
}

/// Token validation response
#[derive(Debug, Serialize, JsonSchema)]
pub struct ValidateTokenResponse {
    /// Whether the token is valid
    pub valid: bool,
    /// User ID (if valid)
    pub user_id: Option<Uuid>,
    /// Tenant ID (if valid)
    pub tenant_id: Option<Uuid>,
    /// Username (if valid)
    pub username: Option<String>,
    /// Email (if valid)
    pub email: Option<String>,
    /// User's roles
    pub roles: Vec<String>,
    /// User's permissions
    pub permissions: Vec<String>,
    /// Token scopes
    pub scopes: Vec<String>,
    /// Token expiration timestamp
    pub expires_at: Option<i64>,
    /// Error message (if invalid)
    pub error: Option<String>,
}

/// Permission check request
#[derive(Debug, Deserialize, JsonSchema)]
pub struct CheckPermissionRequest {
    /// User ID to check
    pub user_id: Uuid,
    /// Resource to check access for (e.g., "users", "orders:123")
    pub resource: String,
    /// Action to check (e.g., "read", "write", "delete")
    pub action: String,
    /// Additional context for ABAC evaluation
    pub context: Option<serde_json::Value>,
}

/// Permission check response
#[derive(Debug, Serialize, JsonSchema)]
pub struct CheckPermissionResponse {
    /// Whether access is allowed
    pub allowed: bool,
    /// Reason for the decision
    pub reason: Option<String>,
    /// Matched policy (if any)
    pub matched_policy: Option<String>,
}

/// Batch permission check request
#[derive(Debug, Deserialize, JsonSchema)]
pub struct BatchCheckPermissionRequest {
    /// User ID to check
    pub user_id: Uuid,
    /// List of resource:action pairs to check
    pub checks: Vec<PermissionCheck>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct PermissionCheck {
    pub resource: String,
    pub action: String,
}

/// Batch permission check response
#[derive(Debug, Serialize, JsonSchema)]
pub struct BatchCheckPermissionResponse {
    /// Results for each check
    pub results: Vec<PermissionCheckResult>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct PermissionCheckResult {
    pub resource: String,
    pub action: String,
    pub allowed: bool,
}

/// Session validation query
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SessionValidationQuery {
    /// Session token
    pub token: Option<String>,
}

/// User info response for integration
#[derive(Debug, Serialize, JsonSchema)]
pub struct IntegrationUserInfo {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub username: String,
    pub email: String,
    pub email_verified: bool,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub display_name: Option<String>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub roles: Vec<RoleInfo>,
    pub groups: Vec<GroupInfo>,
    pub permissions: Vec<String>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct RoleInfo {
    pub id: Uuid,
    pub name: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct GroupInfo {
    pub id: Uuid,
    pub name: String,
    pub path: String,
}

// ============================================
// HANDLERS
// ============================================

/// Validate a token and return user information
///
/// This endpoint validates a JWT token and returns the associated user's information,
/// roles, and permissions. Useful for microservices that need to validate tokens.
///
/// # Example
/// ```http
/// POST /api/v1/integration/validate
/// Content-Type: application/json
/// Authorization: Bearer <api_key>
///
/// {
///   "token": "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9...",
///   "required_scopes": ["read:users"],
///   "required_permissions": ["users:read"]
/// }
/// ```
pub async fn validate_token(
    State(state): State<AppState>,
    Json(request): Json<ValidateTokenRequest>,
) -> impl IntoApiResponse {
    // Decode and validate the JWT token using the oauth service's token validation
    let oauth_service = crate::domain::services::oauth_service::OAuthService::new(
        state.db.clone(),
        state.config.clone(),
    );

    let claims = match oauth_service.validate_access_token(&request.token).await {
        Ok(claims) => claims,
        Err(e) => {
            return (
                StatusCode::OK,
                Json(ValidateTokenResponse {
                    valid: false,
                    user_id: None,
                    tenant_id: None,
                    username: None,
                    email: None,
                    roles: vec![],
                    permissions: vec![],
                    scopes: vec![],
                    expires_at: None,
                    error: Some(e.to_string()),
                }),
            );
        }
    };

    let user_id = claims.sub;
    let tenant_id = claims.tenant_id;

    // Check required scopes
    if let Some(required_scopes) = &request.required_scopes {
        let token_scopes: Vec<&str> = claims.scope.split(' ').collect();
        for required in required_scopes {
            if !token_scopes.contains(&required.as_str()) {
                return (
                    StatusCode::OK,
                    Json(ValidateTokenResponse {
                        valid: false,
                        user_id: Some(user_id),
                        tenant_id: Some(tenant_id),
                        username: None,
                        email: None,
                        roles: vec![],
                        permissions: vec![],
                        scopes: token_scopes.into_iter().map(String::from).collect(),
                        expires_at: Some(claims.exp),
                        error: Some(format!("Missing required scope: {}", required)),
                    }),
                );
            }
        }
    }

    // Get user details
    let user = match state.db.get_user_by_id(tenant_id, user_id).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::OK,
                Json(ValidateTokenResponse {
                    valid: false,
                    user_id: Some(user_id),
                    tenant_id: Some(tenant_id),
                    username: None,
                    email: None,
                    roles: vec![],
                    permissions: vec![],
                    scopes: vec![],
                    expires_at: Some(claims.exp),
                    error: Some("User not found".to_string()),
                }),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ValidateTokenResponse {
                    valid: false,
                    user_id: Some(user_id),
                    tenant_id: Some(tenant_id),
                    username: None,
                    email: None,
                    roles: vec![],
                    permissions: vec![],
                    scopes: vec![],
                    expires_at: Some(claims.exp),
                    error: Some(e.to_string()),
                }),
            );
        }
    };

    // Get user roles
    let roles = state
        .db
        .get_user_roles(tenant_id, user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| r.name)
        .collect();

    // Get user permissions
    let permissions = state
        .db
        .get_user_permissions(tenant_id, user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|p| format!("{}:{}", p.resource, p.action))
        .collect::<Vec<_>>();

    // Check required permissions
    if let Some(required_permissions) = &request.required_permissions {
        for required in required_permissions {
            if !permissions.contains(required) {
                return (
                    StatusCode::OK,
                    Json(ValidateTokenResponse {
                        valid: false,
                        user_id: Some(user_id),
                        tenant_id: Some(tenant_id),
                        username: Some(user.username.clone()),
                        email: Some(user.email.clone()),
                        roles,
                        permissions,
                        scopes: claims.scope.split(' ').map(String::from).collect(),
                        expires_at: Some(claims.exp),
                        error: Some(format!("Missing required permission: {}", required)),
                    }),
                );
            }
        }
    }

    (
        StatusCode::OK,
        Json(ValidateTokenResponse {
            valid: true,
            user_id: Some(user_id),
            tenant_id: Some(tenant_id),
            username: Some(user.username),
            email: Some(user.email),
            roles,
            permissions,
            scopes: claims.scope.split(' ').map(String::from).collect(),
            expires_at: Some(claims.exp),
            error: None,
        }),
    )
}

/// Check if a user has a specific permission
///
/// # Example
/// ```http
/// POST /api/v1/tenants/{tenant_id}/integration/check-permission
/// Content-Type: application/json
/// Authorization: Bearer <api_key>
///
/// {
///   "user_id": "550e8400-e29b-41d4-a716-446655440000",
///   "resource": "orders",
///   "action": "create"
/// }
/// ```
pub async fn check_permission(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CheckPermissionRequest>,
) -> impl IntoApiResponse {
    // First check RBAC permissions
    let permissions = match state
        .db
        .get_user_permissions(tenant_id, request.user_id)
        .await
    {
        Ok(perms) => perms,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(CheckPermissionResponse {
                    allowed: false,
                    reason: Some(e.to_string()),
                    matched_policy: None,
                }),
            );
        }
    };

    // Check if user has the required permission
    let has_permission = permissions.iter().any(|p| {
        (p.resource == request.resource || p.resource == "*")
            && (p.action == request.action || p.action == "*")
    });

    if has_permission {
        return (
            StatusCode::OK,
            Json(CheckPermissionResponse {
                allowed: true,
                reason: Some("RBAC permission matched".to_string()),
                matched_policy: None,
            }),
        );
    }

    // If RBAC doesn't allow, check ABAC policies
    let abac_service = crate::domain::services::abac_service::AbacService::new(state.db.clone());

    // Get user roles and groups for ABAC evaluation
    let roles = state
        .db
        .get_user_roles(tenant_id, request.user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| r.name)
        .collect();

    let groups = state
        .db
        .get_user_groups(tenant_id, request.user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|g| g.name)
        .collect();

    let permission_strs = permissions
        .iter()
        .map(|p| format!("{}:{}", p.resource, p.action))
        .collect();

    // Build policy context
    let context = crate::domain::entities::PolicyContext {
        subject: crate::domain::entities::SubjectContext {
            id: request.user_id,
            tenant_id,
            roles,
            groups,
            permissions: permission_strs,
            attributes: serde_json::json!({}),
        },
        resource: crate::domain::entities::ResourceContext {
            resource_type: request.resource.clone(),
            resource_id: None,
            owner_id: None,
            tenant_id: Some(tenant_id),
            attributes: serde_json::json!({}),
        },
        action: request.action.clone(),
        environment: crate::domain::entities::EnvironmentContext {
            time: chrono::Utc::now(),
            ip_address: None,
            user_agent: None,
            attributes: request.context.unwrap_or(serde_json::json!({})),
        },
    };

    match abac_service.evaluate(tenant_id, &context).await {
        Ok(result) => (
            StatusCode::OK,
            Json(CheckPermissionResponse {
                allowed: result.allowed,
                reason: result.reason,
                matched_policy: result
                    .matched_policies
                    .first()
                    .map(|p| p.policy_name.clone()),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CheckPermissionResponse {
                allowed: false,
                reason: Some(e.to_string()),
                matched_policy: None,
            }),
        ),
    }
}

/// Batch check multiple permissions at once
///
/// # Example
/// ```http
/// POST /api/v1/tenants/{tenant_id}/integration/check-permissions
/// Content-Type: application/json
/// Authorization: Bearer <api_key>
///
/// {
///   "user_id": "550e8400-e29b-41d4-a716-446655440000",
///   "checks": [
///     {"resource": "orders", "action": "read"},
///     {"resource": "orders", "action": "create"},
///     {"resource": "users", "action": "delete"}
///   ]
/// }
/// ```
pub async fn batch_check_permissions(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<BatchCheckPermissionRequest>,
) -> impl IntoApiResponse {
    let permissions = match state
        .db
        .get_user_permissions(tenant_id, request.user_id)
        .await
    {
        Ok(perms) => perms,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::internal(e.to_string())),
            )
                .into_response();
        }
    };

    let results: Vec<PermissionCheckResult> = request
        .checks
        .into_iter()
        .map(|check| {
            let allowed = permissions.iter().any(|p| {
                (p.resource == check.resource || p.resource == "*")
                    && (p.action == check.action || p.action == "*")
            });
            PermissionCheckResult {
                resource: check.resource,
                action: check.action,
                allowed,
            }
        })
        .collect();

    (
        StatusCode::OK,
        Json(BatchCheckPermissionResponse { results }),
    )
        .into_response()
}

/// Get user information for integration
///
/// Returns detailed user information including roles, groups, and permissions.
/// Useful for external services that need to make authorization decisions.
pub async fn get_integration_user(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
) -> impl IntoApiResponse {
    let user = match state.db.get_user_by_id(tenant_id, user_id).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiError::not_found("User not found")),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::internal(e.to_string())),
            )
                .into_response();
        }
    };

    let roles = state
        .db
        .get_user_roles(tenant_id, user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| RoleInfo {
            id: r.id,
            name: r.name,
            display_name: r.display_name,
        })
        .collect();

    let groups = state
        .db
        .get_user_groups(tenant_id, user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|g| GroupInfo {
            id: g.id,
            name: g.name,
            path: g.path,
        })
        .collect();

    let permissions = state
        .db
        .get_user_permissions(tenant_id, user_id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|p| format!("{}:{}", p.resource, p.action))
        .collect();

    (
        StatusCode::OK,
        Json(IntegrationUserInfo {
            id: user.id,
            tenant_id: user.tenant_id,
            username: user.username,
            email: user.email,
            email_verified: user.email_verified,
            first_name: user.first_name,
            last_name: user.last_name,
            display_name: user.display_name,
            locale: Some(user.locale),
            timezone: Some(user.timezone),
            roles,
            groups,
            permissions,
            metadata: user.metadata,
        }),
    )
        .into_response()
}

/// Validate a session and return session info
///
/// This endpoint is useful for SSO and session sharing scenarios.
pub async fn validate_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SessionValidationQuery>,
) -> impl IntoApiResponse {
    // Try to get token from query or Authorization header
    let token = query.token.or_else(|| {
        headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(String::from)
    });

    let token = match token {
        Some(t) => t,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiError::bad_request("Token required")),
            )
                .into_response();
        }
    };

    // Validate the session token
    match state.db.validate_global_session(&token).await {
        Ok(Some(session)) => {
            // Get user info
            let user = state
                .db
                .get_user_by_id(session.tenant_id, session.user_id)
                .await
                .ok()
                .flatten();

            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "valid": true,
                    "session": {
                        "user_id": session.user_id,
                        "tenant_id": session.tenant_id,
                        "is_active": session.is_active,
                        "mfa_verified": session.mfa_verified,
                        "expires_at": session.expires_at
                    },
                    "user": user.map(|u| serde_json::json!({
                        "id": u.id,
                        "username": u.username,
                        "email": u.email
                    }))
                })),
            )
                .into_response()
        }
        Ok(None) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "valid": false,
                "error": "Session not found or expired"
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::internal(e.to_string())),
        )
            .into_response(),
    }
}
