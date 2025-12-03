//! OAuth2/OIDC Service

use aide::OperationIo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::handlers::oauth::{
    AuthorizeRequest, IntrospectRequest, IntrospectResponse, RevokeRequest, TokenRequest,
    UserInfoResponse,
};
use crate::dto::response::ApiError;
use crate::infrastructure::config::Config;
use crate::infrastructure::database::Database;
use crate::infrastructure::security::JwtService;

/// Token response
#[derive(Debug, Serialize, Deserialize, JsonSchema, OperationIo)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
    pub scope: String,
}

/// OAuth2/OIDC Service
pub struct OAuthService {
    db: Database,
    config: Config,
    jwt_service: JwtService,
}

impl OAuthService {
    pub fn new(db: Database, config: Config) -> Self {
        let jwt_service = JwtService::new(&config.security);
        Self {
            db,
            config,
            jwt_service,
        }
    }

    /// Handle authorization request
    pub async fn authorize(&self, request: AuthorizeRequest) -> Result<String, ApiError> {
        // Validate client
        let client = self
            .db
            .get_oauth_client_by_client_id(&request.client_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::bad_request("Invalid client_id"))?;

        // Validate redirect URI
        if !client.is_redirect_uri_valid(&request.redirect_uri) {
            return Err(ApiError::bad_request("Invalid redirect_uri"));
        }

        // For now, return a redirect to the login page with the authorization request
        // In a full implementation, this would show a login/consent page
        let login_url = format!(
            "{}/login?client_id={}&redirect_uri={}&response_type={}&scope={}&state={}",
            self.config.server.external_url,
            request.client_id,
            urlencoding::encode(&request.redirect_uri),
            request.response_type,
            urlencoding::encode(&request.scope.unwrap_or_default()),
            urlencoding::encode(&request.state.unwrap_or_default()),
        );

        Ok(login_url)
    }

    /// Handle token request
    pub async fn token(&self, request: TokenRequest) -> Result<TokenResponse, ApiError> {
        match request.grant_type.as_str() {
            "authorization_code" => self.handle_authorization_code_grant(request).await,
            "refresh_token" => self.handle_refresh_token_grant(request).await,
            "client_credentials" => self.handle_client_credentials_grant(request).await,
            "password" => self.handle_password_grant(request).await,
            _ => Err(ApiError::bad_request("Unsupported grant_type")),
        }
    }

    /// Handle token revocation
    pub async fn revoke(&self, request: RevokeRequest) -> Result<(), ApiError> {
        // Authenticate client if credentials provided
        if let (Some(client_id), Some(client_secret)) =
            (request.client_id.as_ref(), request.client_secret.as_ref())
        {
            self.authenticate_client(client_id, client_secret).await?;
        }

        // Revoke the token
        self.db
            .revoke_token(&request.token)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(())
    }

    /// Handle token introspection
    pub async fn introspect(
        &self,
        request: IntrospectRequest,
    ) -> Result<IntrospectResponse, ApiError> {
        // Authenticate client if credentials provided
        if let (Some(client_id), Some(client_secret)) =
            (request.client_id.as_ref(), request.client_secret.as_ref())
        {
            self.authenticate_client(client_id, client_secret).await?;
        }

        // Validate and introspect the token
        match self.jwt_service.validate_access_token(&request.token) {
            Ok(claims) => Ok(IntrospectResponse {
                active: true,
                scope: Some(claims.scope),
                client_id: claims.client_id,
                username: None, // Would need to fetch from DB
                token_type: Some("Bearer".to_string()),
                exp: Some(claims.exp),
                iat: Some(claims.iat),
                nbf: None,
                sub: Some(claims.sub.to_string()),
                aud: Some(claims.aud),
                iss: Some(claims.iss),
                jti: Some(claims.jti),
            }),
            Err(_) => Ok(IntrospectResponse {
                active: false,
                scope: None,
                client_id: None,
                username: None,
                token_type: None,
                exp: None,
                iat: None,
                nbf: None,
                sub: None,
                aud: None,
                iss: None,
                jti: None,
            }),
        }
    }

    /// Get user info
    pub async fn userinfo(&self, user_id: &Uuid) -> Result<UserInfoResponse, ApiError> {
        let user = self
            .db
            .get_user_by_id_global(*user_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::not_found("User not found"))?;

        Ok(UserInfoResponse {
            sub: user.id.to_string(),
            name: user.full_name(),
            given_name: user.first_name,
            family_name: user.last_name,
            preferred_username: Some(user.username),
            email: Some(user.email.clone()),
            email_verified: Some(user.email_verified),
            phone_number: user.phone,
            phone_number_verified: Some(user.phone_verified),
            locale: Some(user.locale),
            zoneinfo: Some(user.timezone),
            updated_at: Some(user.updated_at.timestamp()),
        })
    }

    /// Validate access token and return claims
    pub async fn validate_access_token(
        &self,
        token: &str,
    ) -> Result<crate::infrastructure::security::AccessTokenClaims, ApiError> {
        self.jwt_service.validate_access_token(token)
    }

    /// Handle authorization code grant
    async fn handle_authorization_code_grant(
        &self,
        request: TokenRequest,
    ) -> Result<TokenResponse, ApiError> {
        let code = request
            .code
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("code is required"))?;

        let redirect_uri = request
            .redirect_uri
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("redirect_uri is required"))?;

        // Validate authorization code
        let auth_code = self
            .db
            .validate_authorization_code(code, redirect_uri)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::bad_request("Invalid or expired authorization code"))?;

        // Validate PKCE if required
        if auth_code.code_challenge.is_some() {
            let verifier = request
                .code_verifier
                .as_ref()
                .ok_or_else(|| ApiError::bad_request("code_verifier is required"))?;
            self.validate_pkce(
                &auth_code.code_challenge.unwrap(),
                auth_code.code_challenge_method.as_deref(),
                verifier,
            )?;
        }

        // Get user and client
        let user = self
            .db
            .get_user_by_id_global(auth_code.user_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::internal("User not found"))?;

        let client = self
            .db
            .get_oauth_client_by_id(auth_code.tenant_id, auth_code.client_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::internal("Client not found"))?;

        // Mark code as used
        self.db
            .mark_authorization_code_used(code)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Generate tokens
        self.generate_tokens(
            &user.id,
            &user.tenant_id,
            &client.client_id,
            &auth_code.scopes.join(" "),
            auth_code.nonce.as_deref(),
        )
        .await
    }

    /// Handle refresh token grant
    async fn handle_refresh_token_grant(
        &self,
        request: TokenRequest,
    ) -> Result<TokenResponse, ApiError> {
        let refresh_token = request
            .refresh_token
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("refresh_token is required"))?;

        // Validate refresh token
        let token_data = self
            .db
            .validate_refresh_token(refresh_token)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::bad_request("Invalid or expired refresh token"))?;

        // Generate new tokens
        self.generate_tokens(
            &token_data.user_id,
            &token_data.tenant_id,
            &token_data.client_id.to_string(),
            &token_data.scopes.join(" "),
            None,
        )
        .await
    }

    /// Handle client credentials grant
    async fn handle_client_credentials_grant(
        &self,
        request: TokenRequest,
    ) -> Result<TokenResponse, ApiError> {
        let client_id = request
            .client_id
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("client_id is required"))?;

        let client_secret = request
            .client_secret
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("client_secret is required"))?;

        // Authenticate client
        let client = self.authenticate_client(client_id, client_secret).await?;

        let scope = request
            .scope
            .unwrap_or_else(|| client.default_scopes.join(" "));

        // Generate access token only (no refresh token for client credentials)
        let access_token = self.jwt_service.create_client_credentials_token(
            &client.tenant_id,
            &client.client_id,
            &scope,
            client
                .access_token_lifetime_seconds
                .unwrap_or(self.config.security.access_token_lifetime_seconds),
        )?;

        Ok(TokenResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: client
                .access_token_lifetime_seconds
                .unwrap_or(self.config.security.access_token_lifetime_seconds)
                as i64,
            refresh_token: None,
            id_token: None,
            scope,
        })
    }

    /// Handle password grant (resource owner password credentials)
    async fn handle_password_grant(
        &self,
        request: TokenRequest,
    ) -> Result<TokenResponse, ApiError> {
        let username = request
            .username
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("username is required"))?;

        let password = request
            .password
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("password is required"))?;

        let client_id = request
            .client_id
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("client_id is required"))?;

        // Get client
        let client = self
            .db
            .get_oauth_client_by_client_id(client_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::bad_request("Invalid client_id"))?;

        // Authenticate user
        let user = self
            .db
            .authenticate_user(&client.tenant_id, username, password)
            .await
            .map_err(|_| ApiError::unauthorized("Invalid username or password"))?
            .ok_or_else(|| ApiError::unauthorized("Invalid username or password"))?;

        let scope = request
            .scope
            .unwrap_or_else(|| client.default_scopes.join(" "));

        // Generate tokens
        self.generate_tokens(&user.id, &user.tenant_id, &client.client_id, &scope, None)
            .await
    }

    /// Authenticate client credentials
    async fn authenticate_client(
        &self,
        client_id: &str,
        client_secret: &str,
    ) -> Result<crate::domain::entities::OAuthClient, ApiError> {
        let client = self
            .db
            .get_oauth_client_by_client_id(client_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::unauthorized("Invalid client credentials"))?;

        // Verify client secret
        if let Some(secret_hash) = &client.client_secret_hash {
            if !crate::domain::services::password_service::verify_password(
                client_secret,
                secret_hash,
            )? {
                return Err(ApiError::unauthorized("Invalid client credentials"));
            }
        } else if !client.is_public {
            return Err(ApiError::unauthorized("Client secret is required"));
        }

        Ok(client)
    }

    /// Validate PKCE code verifier
    fn validate_pkce(
        &self,
        challenge: &str,
        method: Option<&str>,
        verifier: &str,
    ) -> Result<(), ApiError> {
        let expected_challenge = match method {
            Some("S256") | None => {
                use base64::Engine;
                use sha2::{Digest, Sha256};
                let hash = Sha256::digest(verifier.as_bytes());
                base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hash)
            }
            Some("plain") => verifier.to_string(),
            _ => return Err(ApiError::bad_request("Unsupported code_challenge_method")),
        };

        if challenge != expected_challenge {
            return Err(ApiError::bad_request("Invalid code_verifier"));
        }

        Ok(())
    }

    /// Generate access and refresh tokens
    async fn generate_tokens(
        &self,
        user_id: &Uuid,
        tenant_id: &Uuid,
        client_id: &str,
        scope: &str,
        nonce: Option<&str>,
    ) -> Result<TokenResponse, ApiError> {
        let access_token = self.jwt_service.create_access_token(
            user_id,
            tenant_id,
            client_id,
            scope,
            self.config.security.access_token_lifetime_seconds,
        )?;

        let refresh_token = self.jwt_service.create_refresh_token(
            user_id,
            tenant_id,
            client_id,
            scope,
            self.config.security.refresh_token_lifetime_seconds,
        )?;

        // Create ID token if openid scope is requested
        let id_token = if scope.contains("openid") {
            Some(self.jwt_service.create_id_token(
                user_id,
                tenant_id,
                client_id,
                nonce,
                self.config.security.id_token_lifetime_seconds,
            )?)
        } else {
            None
        };

        // Store refresh token
        self.db
            .store_refresh_token(user_id, tenant_id, client_id, &refresh_token, scope)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(TokenResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.security.access_token_lifetime_seconds as i64,
            refresh_token: Some(refresh_token),
            id_token,
            scope: scope.to_string(),
        })
    }
}
