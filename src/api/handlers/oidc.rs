//! OIDC Discovery handlers

use aide::axum::IntoApiResponse;
use axum::response::IntoResponse;
use axum::{Json, extract::State, http::StatusCode};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::api::AppState;

/// OpenID Connect Discovery Document
#[derive(Serialize, JsonSchema, Deserialize)]
pub struct OpenIdConfiguration {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: String,
    pub jwks_uri: String,
    pub revocation_endpoint: String,
    pub introspection_endpoint: String,
    pub response_types_supported: Vec<String>,
    pub subject_types_supported: Vec<String>,
    pub id_token_signing_alg_values_supported: Vec<String>,
    pub scopes_supported: Vec<String>,
    pub token_endpoint_auth_methods_supported: Vec<String>,
    pub claims_supported: Vec<String>,
    pub code_challenge_methods_supported: Vec<String>,
    pub grant_types_supported: Vec<String>,
}

/// Returns the OpenID Connect Discovery Document
pub async fn openid_configuration(State(state): State<AppState>) -> Json<OpenIdConfiguration> {
    let base_url = &state.config.server.external_url;

    Json(OpenIdConfiguration {
        issuer: base_url.clone(),
        authorization_endpoint: format!("{}/oauth/authorize", base_url),
        token_endpoint: format!("{}/oauth/token", base_url),
        userinfo_endpoint: format!("{}/oauth/userinfo", base_url),
        jwks_uri: format!("{}/.well-known/jwks.json", base_url),
        revocation_endpoint: format!("{}/oauth/revoke", base_url),
        introspection_endpoint: format!("{}/oauth/introspect", base_url),
        response_types_supported: vec![
            "code".to_string(),
            "token".to_string(),
            "id_token".to_string(),
            "code token".to_string(),
            "code id_token".to_string(),
            "token id_token".to_string(),
            "code token id_token".to_string(),
        ],
        subject_types_supported: vec!["public".to_string()],
        id_token_signing_alg_values_supported: vec!["RS256".to_string(), "ES256".to_string()],
        scopes_supported: vec![
            "openid".to_string(),
            "profile".to_string(),
            "email".to_string(),
            "phone".to_string(),
            "address".to_string(),
            "offline_access".to_string(),
        ],
        token_endpoint_auth_methods_supported: vec![
            "client_secret_basic".to_string(),
            "client_secret_post".to_string(),
            "none".to_string(),
        ],
        claims_supported: vec![
            "sub".to_string(),
            "iss".to_string(),
            "aud".to_string(),
            "exp".to_string(),
            "iat".to_string(),
            "auth_time".to_string(),
            "nonce".to_string(),
            "name".to_string(),
            "given_name".to_string(),
            "family_name".to_string(),
            "email".to_string(),
            "email_verified".to_string(),
            "phone_number".to_string(),
            "phone_number_verified".to_string(),
            "locale".to_string(),
            "zoneinfo".to_string(),
        ],
        code_challenge_methods_supported: vec!["plain".to_string(), "S256".to_string()],
        grant_types_supported: vec![
            "authorization_code".to_string(),
            "refresh_token".to_string(),
            "client_credentials".to_string(),
            "password".to_string(),
        ],
    })
}

/// Returns the JSON Web Key Set
pub async fn jwks(State(state): State<AppState>) -> impl IntoApiResponse {
    match state.db.get_active_jwks().await {
        Ok(jwks) => Json(jwks).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
