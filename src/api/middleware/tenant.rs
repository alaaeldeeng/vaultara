//! Tenant isolation middleware

use axum::{
    extract::{Path, Request, State},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::dto::response::ApiError;

/// Tenant context extracted from the request
#[derive(Debug, Clone)]
pub struct TenantContext {
    pub tenant_id: Uuid,
}

/// Middleware to verify tenant exists and is not deleted
pub async fn verify_tenant(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    // Verify tenant exists (get_tenant_by_id already filters deleted tenants)
    let tenant = state
        .db
        .get_tenant_by_id(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Tenant not found"))?;

    // Check if deleted
    if tenant.is_deleted() {
        return Err(ApiError::not_found("Tenant not found"));
    }

    Ok(next.run(request).await)
}

/// Middleware to verify user belongs to the tenant
pub async fn verify_user_tenant(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    // First verify the tenant
    let tenant = state
        .db
        .get_tenant_by_id(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Tenant not found"))?;

    if tenant.is_deleted() {
        return Err(ApiError::not_found("Tenant not found"));
    }

    // Verify user belongs to the tenant
    let user = state
        .db
        .get_user_by_id(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    if user.is_none() {
        return Err(ApiError::not_found("User not found in this tenant"));
    }

    Ok(next.run(request).await)
}

/// Validate tenant access based on the authenticated user's tenant
pub fn validate_tenant_access(
    user_tenant_id: Uuid,
    requested_tenant_id: Uuid,
) -> Result<(), ApiError> {
    // In a multi-tenant system, users can only access their own tenant
    // System admins might have cross-tenant access (implement based on roles)
    if user_tenant_id != requested_tenant_id {
        return Err(ApiError::forbidden("Access denied to this tenant"));
    }
    Ok(())
}

/// Tenant isolation layer for data queries
/// This ensures all database queries are scoped to the correct tenant
pub struct TenantIsolation {
    pub tenant_id: Uuid,
}

impl TenantIsolation {
    pub fn new(tenant_id: Uuid) -> Self {
        Self { tenant_id }
    }

    /// Validate that a resource belongs to this tenant
    pub fn validate_resource<T: TenantScoped>(&self, resource: &T) -> Result<(), ApiError> {
        if resource.tenant_id() != self.tenant_id {
            return Err(ApiError::forbidden(
                "Resource does not belong to this tenant",
            ));
        }
        Ok(())
    }
}

/// Trait for resources that are scoped to a tenant
pub trait TenantScoped {
    fn tenant_id(&self) -> Uuid;
}
