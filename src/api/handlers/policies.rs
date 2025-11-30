//! ABAC Policy handlers

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::{
    AbacPolicy, EnvironmentContext, PolicyContext, PolicyEvaluationResult, ResourceContext,
    SubjectContext,
};
use crate::domain::services::abac_service::AbacService;
use crate::dto::request::{CreateAbacPolicyRequest, ValidateRequest};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List ABAC policies for a tenant
pub async fn list_policies(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<AbacPolicy>>, ApiError> {
    // For simplicity, get all policies and paginate
    let policies = state
        .db
        .get_active_policies(tenant_id, "*", "*")
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = policies.len() as i64;
    let start = pagination.offset() as usize;
    let end = std::cmp::min(start + pagination.limit() as usize, policies.len());
    let paginated = policies
        .get(start..end)
        .map(|s| s.to_vec())
        .unwrap_or_default();

    Ok(Json(PaginatedResponse {
        data: paginated,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific policy
pub async fn get_policy(
    State(state): State<AppState>,
    Path((tenant_id, policy_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<AbacPolicy>>, ApiError> {
    let policies = state
        .db
        .get_active_policies(tenant_id, "*", "*")
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let policy = policies
        .into_iter()
        .find(|p| p.id == policy_id)
        .ok_or_else(|| ApiError::not_found("Policy not found"))?;

    Ok(Json(ApiResponse::success(policy)))
}

/// Create a new ABAC policy
pub async fn create_policy(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateAbacPolicyRequest>,
) -> Result<(StatusCode, Json<ApiResponse<AbacPolicy>>), ApiError> {
    request.validate_request()?;

    let policy = state
        .db
        .create_abac_policy(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(policy))))
}

/// Evaluate policies for an access request
#[derive(Debug, serde::Deserialize, JsonSchema, OperationIo)]
pub struct EvaluateRequest {
    pub subject_id: Uuid,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub action: String,
    pub context: Option<serde_json::Value>,
}

pub async fn evaluate_policies(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<EvaluateRequest>,
) -> Result<Json<PolicyEvaluationResult>, ApiError> {
    let abac_service = AbacService::new(state.db.clone());

    // Get user roles and groups
    let user_roles = state
        .db
        .get_user_roles(tenant_id, request.subject_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let user_groups = state
        .db
        .get_user_groups(tenant_id, request.subject_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Get user permissions
    let mut permissions = Vec::new();
    for role in &user_roles {
        let role_perms = state
            .db
            .get_role_permissions(tenant_id, role.id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;
        for perm in role_perms {
            permissions.push(format!("{}:{}", perm.resource, perm.action));
        }
    }

    // Build context
    let context = PolicyContext {
        subject: SubjectContext {
            id: request.subject_id,
            tenant_id,
            roles: user_roles.iter().map(|r| r.name.clone()).collect(),
            groups: user_groups.iter().map(|g| g.name.clone()).collect(),
            permissions,
            attributes: request.context.clone().unwrap_or(serde_json::json!({})),
        },
        resource: ResourceContext {
            resource_type: request.resource_type,
            resource_id: request.resource_id,
            owner_id: None,
            tenant_id: Some(tenant_id),
            attributes: serde_json::json!({}),
        },
        action: request.action,
        environment: EnvironmentContext::default(),
    };

    let result = abac_service.evaluate(tenant_id, &context).await?;

    Ok(Json(result))
}

/// Quick check if action is allowed (simpler API)
#[derive(Debug, serde::Deserialize, JsonSchema, OperationIo)]
pub struct QuickCheckRequest {
    pub resource: String,
    pub action: String,
}

#[derive(Debug, serde::Serialize, JsonSchema, OperationIo)]
pub struct QuickCheckResponse {
    pub allowed: bool,
}

pub async fn quick_check(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    Query(request): Query<QuickCheckRequest>,
) -> Result<Json<QuickCheckResponse>, ApiError> {
    let abac_service = AbacService::new(state.db.clone());

    // Get user roles
    let user_roles = state
        .db
        .get_user_roles(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let user_groups = state
        .db
        .get_user_groups(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let context = PolicyContext {
        subject: SubjectContext {
            id: user_id,
            tenant_id,
            roles: user_roles.iter().map(|r| r.name.clone()).collect(),
            groups: user_groups.iter().map(|g| g.name.clone()).collect(),
            permissions: vec![],
            attributes: serde_json::json!({}),
        },
        resource: ResourceContext {
            resource_type: request.resource.clone(),
            resource_id: None,
            owner_id: None,
            tenant_id: Some(tenant_id),
            attributes: serde_json::json!({}),
        },
        action: request.action,
        environment: EnvironmentContext::default(),
    };

    let result = abac_service.evaluate(tenant_id, &context).await?;

    Ok(Json(QuickCheckResponse {
        allowed: result.allowed,
    }))
}
