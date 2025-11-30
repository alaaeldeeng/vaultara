//! JWT Key management handlers

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::domain::entities::JwtKey;
use crate::dto::response::{ApiError, ApiResponse};

/// List all JWT keys for a tenant
pub async fn list_keys(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<JwtKey>>>, ApiError> {
    let keys = state
        .db
        .list_jwt_keys(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(keys)))
}

/// Rotate JWT keys - creates new key and marks current as non-current
pub async fn rotate_keys(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<(StatusCode, Json<ApiResponse<JwtKey>>), ApiError> {
    let key = state
        .db
        .rotate_jwt_keys(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(key))))
}
