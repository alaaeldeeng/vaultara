//! User management handlers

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
    AssignGroupRequest, AssignRoleRequest, CreateUserRequest, UpdateUserRequest, ValidateRequest,
};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List all users in a tenant
pub async fn list_users(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<User>>, ApiError> {
    let users = state
        .db
        .list_users(tenant_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_users(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: users,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific user by ID
pub async fn get_user(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<User>>, ApiError> {
    let user = state
        .db
        .get_user_by_id(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    Ok(Json(ApiResponse::success(user)))
}

/// Create a new user
pub async fn create_user(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<ApiResponse<User>>), ApiError> {
    request.validate_request()?;

    let user = state
        .db
        .create_user(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(user))))
}

/// Update a user
pub async fn update_user(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<User>>, ApiError> {
    request.validate_request()?;

    let user = state
        .db
        .update_user(tenant_id, user_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    Ok(Json(ApiResponse::success(user)))
}

/// Soft delete a user
pub async fn delete_user(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_user(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get roles assigned to a user
pub async fn get_user_roles(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Vec<Role>>>, ApiError> {
    let roles = state
        .db
        .get_user_roles(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(roles)))
}

/// Assign a role to a user
pub async fn assign_role(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssignRoleRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .assign_role_to_user(tenant_id, user_id, request.role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Remove a role from a user
pub async fn remove_role(
    State(state): State<AppState>,
    Path((tenant_id, user_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .remove_role_from_user(tenant_id, user_id, role_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get groups assigned to a user
pub async fn get_user_groups(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Vec<Group>>>, ApiError> {
    let groups = state
        .db
        .get_user_groups(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(groups)))
}

/// Assign a group to a user
pub async fn assign_group(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssignGroupRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .assign_group_to_user(tenant_id, user_id, request.group_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Remove a group from a user
pub async fn remove_group(
    State(state): State<AppState>,
    Path((tenant_id, user_id, group_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .remove_group_from_user(tenant_id, user_id, group_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
