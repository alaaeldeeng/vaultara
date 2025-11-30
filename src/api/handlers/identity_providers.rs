//! Identity Provider handlers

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
use crate::domain::entities::{IdentityProvider, IdpStatus};
use crate::domain::services::idp_service::IdpService;
use crate::dto::request::{CreateIdentityProviderRequest, ValidateRequest};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

/// List identity providers for a tenant
pub async fn list_identity_providers(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<IdentityProvider>>, ApiError> {
    let providers = state
        .db
        .get_identity_providers(tenant_id, None)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = providers.len() as i64;
    let start = pagination.offset() as usize;
    let end = std::cmp::min(start + pagination.limit() as usize, providers.len());
    let paginated = providers[start..end].to_vec();

    Ok(Json(PaginatedResponse {
        data: paginated,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific identity provider
pub async fn get_identity_provider(
    State(state): State<AppState>,
    Path((tenant_id, provider_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<IdentityProvider>>, ApiError> {
    let provider = state
        .db
        .get_identity_provider_by_id(provider_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Identity provider not found"))?;

    if provider.tenant_id != tenant_id {
        return Err(ApiError::not_found("Identity provider not found"));
    }

    Ok(Json(ApiResponse::success(provider)))
}

/// Create a new identity provider
pub async fn create_identity_provider(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateIdentityProviderRequest>,
) -> Result<(StatusCode, Json<ApiResponse<IdentityProvider>>), ApiError> {
    request.validate_request()?;

    let provider = state
        .db
        .create_identity_provider(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(provider))))
}

/// Get active providers for login
pub async fn get_login_providers(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<IdentityProvider>>>, ApiError> {
    let providers = state
        .db
        .get_identity_providers(tenant_id, Some(IdpStatus::Active))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(providers)))
}

/// Get login providers for a specific group
pub async fn get_group_login_providers(
    State(state): State<AppState>,
    Path((tenant_id, group_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<Vec<IdentityProvider>>>, ApiError> {
    let idp_service = IdpService::new(state.db.clone());
    let providers = idp_service
        .get_group_login_providers(tenant_id, group_id)
        .await?;

    Ok(Json(ApiResponse::success(providers)))
}

/// Get authorization URL for IdP login
#[derive(Debug, serde::Deserialize, JsonSchema, OperationIo)]
pub struct AuthUrlRequest {
    pub redirect_uri: String,
}

#[derive(Debug, serde::Serialize, JsonSchema, OperationIo)]
pub struct AuthUrlResponse {
    pub authorization_url: String,
}

pub async fn get_authorization_url(
    State(state): State<AppState>,
    Path((_tenant_id, provider_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<AuthUrlRequest>,
) -> Result<Json<AuthUrlResponse>, ApiError> {
    let idp_service = IdpService::new(state.db.clone());
    let url = idp_service
        .build_authorization_url(provider_id, &query.redirect_uri)
        .await?;

    Ok(Json(AuthUrlResponse {
        authorization_url: url,
    }))
}
