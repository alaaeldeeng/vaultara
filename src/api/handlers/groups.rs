//! Group management handlers

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::{Group, Role, User};
use crate::dto::request::{
    AssignRoleRequest, CreateGroupRequest, UpdateGroupRequest, ValidateRequest,
};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List all groups in a tenant
pub async fn list_groups(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<Group>>, ApiError> {
    let groups = state
        .db
        .list_groups(tenant_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_groups(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: groups,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific group by ID
pub async fn get_group(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Group>>, ApiError> {
    let group = state
        .db
        .get_group_by_id(tenant_id, group_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Group not found"))?;

    Ok(Json(ApiResponse::success(group)))
}

/// Create a new group
pub async fn create_group(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateGroupRequest>,
) -> Result<(StatusCode, Json<ApiResponse<Group>>), ApiError> {
    request.validate_request()?;

    let group = state
        .db
        .create_group(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(group))))
}

/// Update a group
pub async fn update_group(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateGroupRequest>,
) -> Result<Json<ApiResponse<Group>>, ApiError> {
    request.validate_request()?;

    let group = state
        .db
        .update_group(tenant_id, group_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Group not found"))?;

    Ok(Json(ApiResponse::success(group)))
}

/// Soft delete a group
pub async fn delete_group(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_group(tenant_id, group_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get members of a group
pub async fn get_group_members(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<User>>, ApiError> {
    let members = state
        .db
        .get_group_members(tenant_id, group_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_group_members(tenant_id, group_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: members,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get roles assigned to a group
pub async fn get_group_roles(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Vec<Role>>>, ApiError> {
    let roles = state
        .db
        .get_group_roles(tenant_id, group_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(roles)))
}

/// Assign a role to a group
pub async fn assign_role(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssignRoleRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .assign_role_to_group(tenant_id, group_id, request.role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Remove a role from a group
pub async fn remove_role(
    State(state): State<AppState>,
    Path((tenant_id, group_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .remove_role_from_group(tenant_id, group_id, role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
