//! Global session handlers for cross-domain authentication

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::AuthenticatedUser;
use crate::domain::entities::{GlobalSession, SessionValidation};
use crate::domain::services::session_service::SessionService;
use crate::dto::response::{ApiError, ApiResponse};

/// Create a new global session
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct CreateGlobalSessionRequest {
    pub allowed_domains: Option<Vec<String>>,
    pub origin_domain: Option<String>,
}

#[derive(Debug, Serialize, OperationIo, JsonSchema)]
pub struct GlobalSessionCreated {
    pub session_id: Uuid,
    pub session_token: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

pub async fn create_global_session(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Json(request): Json<CreateGlobalSessionRequest>,
) -> Result<(StatusCode, Json<GlobalSessionCreated>), ApiError> {
    let session_service = SessionService::new(state.db.clone());

    let origin = request
        .origin_domain
        .unwrap_or_else(|| "localhost".to_string());
    let allowed = request.allowed_domains.unwrap_or_default();

    let (session, token) = session_service
        .create_global_session(
            user.user_id,
            user.tenant_id,
            &origin,
            allowed,
            None, // user_agent from request headers in production
            None, // ip_address from connection info in production
            168,  // 1 week
        )
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(GlobalSessionCreated {
            session_id: session.id,
            session_token: token,
            expires_at: session.expires_at,
        }),
    ))
}

/// Validate a global session
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct ValidateSessionQuery {
    pub domain: String,
    #[serde(default)]
    pub require_mfa: bool,
}

pub async fn validate_global_session(
    State(state): State<AppState>,
    Path(session_token): Path<String>,
    Query(query): Query<ValidateSessionQuery>,
) -> Result<Json<SessionValidation>, ApiError> {
    let session_service = SessionService::new(state.db.clone());

    let validation = session_service
        .validate_session(&session_token, &query.domain, query.require_mfa)
        .await?;

    Ok(Json(validation))
}

/// Create a domain transfer token
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct DomainTransferRequest {
    pub target_domain: String,
}

#[derive(Debug, Serialize, OperationIo, JsonSchema)]
pub struct DomainTransferResponse {
    pub transfer_token: String,
    pub transfer_url: String,
}

pub async fn create_domain_transfer(
    State(state): State<AppState>,
    Path(session_token): Path<String>,
    Json(request): Json<DomainTransferRequest>,
) -> Result<Json<DomainTransferResponse>, ApiError> {
    let session_service = SessionService::new(state.db.clone());

    let token = session_service
        .create_domain_transfer_token(&session_token, &request.target_domain)
        .await?;

    let transfer_url = format!(
        "https://{}/auth/transfer?token={}",
        request.target_domain,
        urlencoding::encode(&token)
    );

    Ok(Json(DomainTransferResponse {
        transfer_token: token,
        transfer_url,
    }))
}

/// Redeem a domain transfer token
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct RedeemTransferRequest {
    pub token: String,
    pub domain: String,
}

#[derive(Debug, Serialize, OperationIo, JsonSchema)]
pub struct RedeemTransferResponse {
    pub session: GlobalSession,
    pub user_id: Uuid,
    pub tenant_id: Uuid,
}

pub async fn redeem_domain_transfer(
    State(state): State<AppState>,
    Json(request): Json<RedeemTransferRequest>,
) -> Result<Json<RedeemTransferResponse>, ApiError> {
    let session_service = SessionService::new(state.db.clone());

    let session = session_service
        .redeem_domain_transfer_token(&request.token, &request.domain)
        .await?;

    Ok(Json(RedeemTransferResponse {
        user_id: session.user_id,
        tenant_id: session.tenant_id,
        session,
    }))
}

/// Get active global sessions for user
pub async fn get_user_global_sessions(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<ApiResponse<Vec<GlobalSession>>>, ApiError> {
    let session_service = SessionService::new(state.db.clone());
    let sessions = session_service.get_user_sessions(user.user_id).await?;

    Ok(Json(ApiResponse::success(sessions)))
}

/// End a global session
pub async fn end_global_session(
    State(state): State<AppState>,
    Path(session_token): Path<String>,
) -> Result<StatusCode, ApiError> {
    let session_service = SessionService::new(state.db.clone());
    session_service.end_session(&session_token).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// End all global sessions for user
pub async fn end_all_global_sessions(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<StatusCode, ApiError> {
    let session_service = SessionService::new(state.db.clone());
    session_service.end_all_user_sessions(user.user_id).await?;

    Ok(StatusCode::NO_CONTENT)
}
