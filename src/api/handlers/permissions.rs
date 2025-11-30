//! Permission management handlers

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::Permission;
use crate::dto::request::{CreatePermissionRequest, UpdatePermissionRequest, ValidateRequest};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List all permissions in a tenant
pub async fn list_permissions(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<Permission>>, ApiError> {
    let permissions = state
        .db
        .list_permissions(tenant_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_permissions(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: permissions,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific permission by ID
pub async fn get_permission(
    State(state): State<AppState>,
    Path((tenant_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Permission>>, ApiError> {
    let permission = state
        .db
        .get_permission_by_id(tenant_id, permission_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Permission not found"))?;

    Ok(Json(ApiResponse::success(permission)))
}

/// Create a new permission
pub async fn create_permission(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreatePermissionRequest>,
) -> Result<(StatusCode, Json<ApiResponse<Permission>>), ApiError> {
    request.validate_request()?;

    let permission = state
        .db
        .create_permission(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(permission))))
}

/// Update a permission
pub async fn update_permission(
    State(state): State<AppState>,
    Path((tenant_id, permission_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdatePermissionRequest>,
) -> Result<Json<ApiResponse<Permission>>, ApiError> {
    request.validate_request()?;

    let permission = state
        .db
        .update_permission(tenant_id, permission_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Permission not found"))?;

    Ok(Json(ApiResponse::success(permission)))
}

/// Soft delete a permission
pub async fn delete_permission(
    State(state): State<AppState>,
    Path((tenant_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_permission(tenant_id, permission_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
