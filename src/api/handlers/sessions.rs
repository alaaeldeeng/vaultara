//! Session management handlers

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::Session;
use crate::dto::response::{ApiError, PaginatedResponse};

/// List all active sessions in a tenant
pub async fn list_sessions(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<Session>>, ApiError> {
    let sessions = state
        .db
        .list_sessions(tenant_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_sessions(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: sessions,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Revoke a specific session
pub async fn revoke_session(
    State(state): State<AppState>,
    Path((tenant_id, session_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .revoke_session(tenant_id, session_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get sessions for a specific user
pub async fn get_user_sessions(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<Session>>, ApiError> {
    let sessions = state
        .db
        .get_user_sessions(tenant_id, user_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_user_sessions(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: sessions,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Revoke all sessions for a specific user
pub async fn revoke_user_sessions(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .revoke_user_sessions(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
