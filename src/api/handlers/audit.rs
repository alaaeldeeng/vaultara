//! Audit log handlers

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, Query, State},
};
use schemars::JsonSchema;
use serde::Deserialize;
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::AuditLog;
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// Query parameters for audit log filtering
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct AuditLogQuery {
    #[serde(flatten)]
    pub pagination: Pagination,
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub actor_id: Option<Uuid>,
    pub from: Option<String>,
    pub to: Option<String>,
}

/// List audit logs in a tenant
pub async fn list_audit_logs(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(query): Query<AuditLogQuery>,
) -> Result<Json<PaginatedResponse<AuditLog>>, ApiError> {
    let logs = state
        .db
        .list_audit_logs(
            tenant_id,
            query.action.as_deref(),
            query.resource_type.as_deref(),
            query.actor_id,
            query.pagination.limit(),
            query.pagination.offset(),
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_audit_logs(
            tenant_id,
            query.action.as_deref(),
            query.resource_type.as_deref(),
            query.actor_id,
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: logs,
        total,
        page: query.pagination.page,
        per_page: query.pagination.per_page,
    }))
}

/// Get a specific audit log entry
pub async fn get_audit_log(
    State(state): State<AppState>,
    Path((tenant_id, log_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<AuditLog>>, ApiError> {
    let log = state
        .db
        .get_audit_log(tenant_id, log_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Audit log not found"))?;

    Ok(Json(ApiResponse::success(log)))
}
