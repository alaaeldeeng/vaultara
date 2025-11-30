//! Role management handlers

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::{Permission, Role};
use crate::dto::request::{
    AssignPermissionRequest, CreateRoleRequest, UpdateRoleRequest, ValidateRequest,
};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List all roles in a tenant
pub async fn list_roles(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<Role>>, ApiError> {
    let roles = state
        .db
        .list_roles(tenant_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_roles(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: roles,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific role by ID
pub async fn get_role(
    State(state): State<AppState>,
    Path((tenant_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Role>>, ApiError> {
    let role = state
        .db
        .get_role_by_id(tenant_id, role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Role not found"))?;

    Ok(Json(ApiResponse::success(role)))
}

/// Create a new role
pub async fn create_role(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateRoleRequest>,
) -> Result<(StatusCode, Json<ApiResponse<Role>>), ApiError> {
    request.validate_request()?;

    let role = state
        .db
        .create_role(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(role))))
}

/// Update a role
pub async fn update_role(
    State(state): State<AppState>,
    Path((tenant_id, role_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateRoleRequest>,
) -> Result<Json<ApiResponse<Role>>, ApiError> {
    request.validate_request()?;

    let role = state
        .db
        .update_role(tenant_id, role_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Role not found"))?;

    Ok(Json(ApiResponse::success(role)))
}

/// Soft delete a role
pub async fn delete_role(
    State(state): State<AppState>,
    Path((tenant_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_role(tenant_id, role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get permissions assigned to a role
pub async fn get_role_permissions(
    State(state): State<AppState>,
    Path((tenant_id, role_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Vec<Permission>>>, ApiError> {
    let permissions = state
        .db
        .get_role_permissions(tenant_id, role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(permissions)))
}

/// Assign a permission to a role
pub async fn assign_permission(
    State(state): State<AppState>,
    Path((tenant_id, role_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssignPermissionRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .assign_permission_to_role(tenant_id, role_id, request.permission_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Remove a permission from a role
pub async fn remove_permission(
    State(state): State<AppState>,
    Path((tenant_id, role_id, permission_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .remove_permission_from_role(tenant_id, role_id, permission_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
