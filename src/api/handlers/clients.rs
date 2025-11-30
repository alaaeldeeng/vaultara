//! OAuth Client management handlers

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::OAuthClient;
use crate::dto::request::{CreateOAuthClientRequest, UpdateOAuthClientRequest, ValidateRequest};
use crate::dto::response::{ApiError, ApiResponse, ClientSecretResponse, PaginatedResponse};

/// List all OAuth clients in a tenant
pub async fn list_clients(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<OAuthClient>>, ApiError> {
    let clients = state
        .db
        .list_oauth_clients(tenant_id, pagination.limit(), pagination.offset())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_oauth_clients(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: clients,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific OAuth client by ID
pub async fn get_client(
    State(state): State<AppState>,
    Path((tenant_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<OAuthClient>>, ApiError> {
    let client = state
        .db
        .get_oauth_client_by_id(tenant_id, client_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("OAuth client not found"))?;

    Ok(Json(ApiResponse::success(client)))
}

/// Create a new OAuth client
pub async fn create_client(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateOAuthClientRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ClientSecretResponse>>), ApiError> {
    request.validate_request()?;

    let (client, secret) = state
        .db
        .create_oauth_client(tenant_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let response = ClientSecretResponse {
        client,
        client_secret: secret,
    };

    Ok((StatusCode::CREATED, Json(ApiResponse::success(response))))
}

/// Update an OAuth client
pub async fn update_client(
    State(state): State<AppState>,
    Path((tenant_id, client_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateOAuthClientRequest>,
) -> Result<Json<ApiResponse<OAuthClient>>, ApiError> {
    request.validate_request()?;

    let client = state
        .db
        .update_oauth_client(tenant_id, client_id, &request)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("OAuth client not found"))?;

    Ok(Json(ApiResponse::success(client)))
}

/// Soft delete an OAuth client
pub async fn delete_client(
    State(state): State<AppState>,
    Path((tenant_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_oauth_client(tenant_id, client_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Regenerate OAuth client secret
pub async fn regenerate_secret(
    State(state): State<AppState>,
    Path((tenant_id, client_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<ClientSecretResponse>>, ApiError> {
    let (client, secret) = state
        .db
        .regenerate_oauth_client_secret(tenant_id, client_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("OAuth client not found"))?;

    let response = ClientSecretResponse {
        client,
        client_secret: secret,
    };

    Ok(Json(ApiResponse::success(response)))
}
