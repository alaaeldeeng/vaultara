//! OAuth2 handlers

use aide::OperationIo;
use axum::{
    Form, Json,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::api::AppState;
use crate::api::extractors::AuthenticatedUser;
use crate::domain::services::oauth_service::{OAuthService, TokenResponse};
use crate::dto::response::ApiError;

/// Authorization request parameters
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct AuthorizeRequest {
    pub response_type: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub scope: Option<String>,
    pub state: Option<String>,
    pub nonce: Option<String>,
    pub code_challenge: Option<String>,
    pub code_challenge_method: Option<String>,
}

/// Token request parameters
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct TokenRequest {
    pub grant_type: String,
    pub code: Option<String>,
    pub redirect_uri: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub refresh_token: Option<String>,
    pub scope: Option<String>,
    pub code_verifier: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}

/// Token revocation request
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct RevokeRequest {
    pub token: String,
    pub token_type_hint: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
}

/// Token introspection request
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct IntrospectRequest {
    pub token: String,
    pub token_type_hint: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
}

/// Token introspection response
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
pub struct IntrospectResponse {
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iat: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nbf: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aud: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iss: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jti: Option<String>,
}

/// UserInfo response
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
pub struct UserInfoResponse {
    pub sub: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub given_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number_verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoneinfo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<i64>,
}

/// Authorization endpoint - initiates OAuth2 flow
pub async fn authorize(
    State(state): State<AppState>,
    Query(params): Query<AuthorizeRequest>,
) -> Result<Response, ApiError> {
    let oauth_service = OAuthService::new(state.db.clone(), state.config.clone());

    match oauth_service.authorize(params).await {
        Ok(redirect_url) => Ok(Redirect::to(&redirect_url).into_response()),
        Err(e) => Err(e),
    }
}

/// Token endpoint - exchanges authorization code for tokens
pub async fn token(
    State(state): State<AppState>,
    Form(params): Form<TokenRequest>,
) -> Result<Json<TokenResponse>, ApiError> {
    let oauth_service = OAuthService::new(state.db.clone(), state.config.clone());

    match oauth_service.token(params).await {
        Ok(response) => Ok(Json(response)),
        Err(e) => Err(e),
    }
}

/// Token revocation endpoint
pub async fn revoke(
    State(state): State<AppState>,
    Form(params): Form<RevokeRequest>,
) -> Result<StatusCode, ApiError> {
    let oauth_service = OAuthService::new(state.db.clone(), state.config.clone());

    match oauth_service.revoke(params).await {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => Err(e),
    }
}

/// Token introspection endpoint
pub async fn introspect(
    State(state): State<AppState>,
    Form(params): Form<IntrospectRequest>,
) -> Result<Json<IntrospectResponse>, ApiError> {
    let oauth_service = OAuthService::new(state.db.clone(), state.config.clone());

    match oauth_service.introspect(params).await {
        Ok(response) => Ok(Json(response)),
        Err(e) => Err(e),
    }
}

/// UserInfo endpoint - returns authenticated user's claims
pub async fn userinfo(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<UserInfoResponse>, ApiError> {
    let oauth_service = OAuthService::new(state.db.clone(), state.config.clone());

    match oauth_service.userinfo(&user.user_id).await {
        Ok(response) => Ok(Json(response)),
        Err(e) => Err(e),
    }
}
