//! Tenant management handlers

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::Tenant;
use crate::dto::request::{CreateTenantRequest, UpdateTenantRequest, ValidateRequest};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List all tenants
pub async fn list_tenants(
    State(state): State<AppState>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<Tenant>>, ApiError> {
    let tenants = state
        .db
        .list_tenants(pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_tenants()
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: tenants,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific tenant by ID
pub async fn get_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<ApiResponse<Tenant>>, ApiError> {
    let tenant = state
        .db
        .get_tenant_by_id(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Tenant not found"))?;

    Ok(Json(ApiResponse::success(tenant)))
}

/// Create a new tenant
pub async fn create_tenant(
    State(state): State<AppState>,
    Json(request): Json<CreateTenantRequest>,
) -> Result<(StatusCode, Json<ApiResponse<Tenant>>), ApiError> {
    request.validate_request()?;

    let tenant = state
        .db
        .create_tenant(&request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(tenant))))
}

/// Update a tenant
pub async fn update_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<UpdateTenantRequest>,
) -> Result<Json<ApiResponse<Tenant>>, ApiError> {
    request.validate_request()?;

    let tenant = state
        .db
        .update_tenant(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Tenant not found"))?;

    Ok(Json(ApiResponse::success(tenant)))
}

/// Soft delete a tenant
pub async fn delete_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_tenant(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
