//! Authentication extractor

use aide::OperationIo;
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use uuid::Uuid;

use crate::api::AppState;
use crate::dto::response::ApiError;
use crate::infrastructure::security::JwtService;

/// Authenticated user extracted from the request
#[derive(Debug, Clone, OperationIo)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub scopes: Vec<String>,
    pub client_id: Option<String>,
}

impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Extract the Authorization header
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("Missing authorization header"))?;

        // Ensure it's a Bearer token
        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| ApiError::unauthorized("Invalid authorization header format"))?;

        // Validate the token
        let jwt_service = JwtService::new(&state.config.security);
        let claims = jwt_service
            .validate_access_token(token)
            .map_err(|_| ApiError::unauthorized("Invalid or expired token"))?;

        Ok(AuthenticatedUser {
            user_id: claims.sub,
            tenant_id: claims.tenant_id,
            scopes: claims.scope.split_whitespace().map(String::from).collect(),
            client_id: claims.client_id,
        })
    }
}

/// Optional authenticated user - doesn't fail if no auth header present
#[derive(Debug, Clone, OperationIo)]
pub struct OptionalAuthenticatedUser(pub Option<AuthenticatedUser>);

impl FromRequestParts<AppState> for OptionalAuthenticatedUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        match AuthenticatedUser::from_request_parts(parts, state).await {
            Ok(user) => Ok(OptionalAuthenticatedUser(Some(user))),
            Err(_) => Ok(OptionalAuthenticatedUser(None)),
        }
    }
}
