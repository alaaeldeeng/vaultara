//! JWT token handling

use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::dto::response::ApiError;
use crate::infrastructure::config::SecurityConfig;

/// JWT Service for token generation and validation
pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    issuer: String,
}

/// Access token claims
#[derive(Debug, Serialize, Deserialize)]
pub struct AccessTokenClaims {
    pub sub: Uuid,
    pub tenant_id: Uuid,
    pub iss: String,
    pub aud: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub scope: String,
    pub client_id: Option<String>,
    #[serde(rename = "type")]
    pub token_type: String,
}

/// Refresh token claims
#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshTokenClaims {
    pub sub: Uuid,
    pub tenant_id: Uuid,
    pub iss: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub scope: String,
    pub client_id: String,
    #[serde(rename = "type")]
    pub token_type: String,
}

/// ID token claims (OpenID Connect)
#[derive(Debug, Serialize, Deserialize)]
pub struct IdTokenClaims {
    pub sub: Uuid,
    pub iss: String,
    pub aud: String,
    pub exp: i64,
    pub iat: i64,
    pub auth_time: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_verified: Option<bool>,
}

/// Client credentials token claims
#[derive(Debug, Serialize, Deserialize)]
pub struct ClientCredentialsClaims {
    pub tenant_id: Uuid,
    pub iss: String,
    pub aud: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub scope: String,
    pub client_id: String,
    #[serde(rename = "type")]
    pub token_type: String,
}

/// JSON Web Key Set
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwkSet {
    pub keys: Vec<Jwk>,
}

/// JSON Web Key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Jwk {
    pub kty: String,
    pub kid: String,
    #[serde(rename = "use")]
    pub key_use: String,
    pub alg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub e: Option<String>,
}

impl JwtService {
    pub fn new(config: &SecurityConfig) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(config.jwt_secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            issuer: config.jwt_issuer.clone(),
        }
    }

    /// Create an access token
    pub fn create_access_token(
        &self,
        user_id: &Uuid,
        tenant_id: &Uuid,
        client_id: &str,
        scope: &str,
        lifetime_seconds: i32,
    ) -> Result<String, ApiError> {
        let now = Utc::now();
        let exp = now + Duration::seconds(lifetime_seconds as i64);

        let claims = AccessTokenClaims {
            sub: *user_id,
            tenant_id: *tenant_id,
            iss: self.issuer.clone(),
            aud: client_id.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti: Uuid::new_v4().to_string(),
            scope: scope.to_string(),
            client_id: Some(client_id.to_string()),
            token_type: "access_token".to_string(),
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| ApiError::internal(format!("Failed to create access token: {}", e)))
    }

    /// Create a refresh token
    pub fn create_refresh_token(
        &self,
        user_id: &Uuid,
        tenant_id: &Uuid,
        client_id: &str,
        scope: &str,
        lifetime_seconds: i32,
    ) -> Result<String, ApiError> {
        let now = Utc::now();
        let exp = now + Duration::seconds(lifetime_seconds as i64);

        let claims = RefreshTokenClaims {
            sub: *user_id,
            tenant_id: *tenant_id,
            iss: self.issuer.clone(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti: Uuid::new_v4().to_string(),
            scope: scope.to_string(),
            client_id: client_id.to_string(),
            token_type: "refresh_token".to_string(),
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| ApiError::internal(format!("Failed to create refresh token: {}", e)))
    }

    /// Create an ID token (OpenID Connect)
    pub fn create_id_token(
        &self,
        user_id: &Uuid,
        _tenant_id: &Uuid,
        client_id: &str,
        nonce: Option<&str>,
        lifetime_seconds: i32,
    ) -> Result<String, ApiError> {
        let now = Utc::now();
        let exp = now + Duration::seconds(lifetime_seconds as i64);

        let claims = IdTokenClaims {
            sub: *user_id,
            iss: self.issuer.clone(),
            aud: client_id.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            auth_time: now.timestamp(),
            nonce: nonce.map(String::from),
            name: None,
            email: None,
            email_verified: None,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| ApiError::internal(format!("Failed to create ID token: {}", e)))
    }

    /// Create a client credentials token
    pub fn create_client_credentials_token(
        &self,
        tenant_id: &Uuid,
        client_id: &str,
        scope: &str,
        lifetime_seconds: i32,
    ) -> Result<String, ApiError> {
        let now = Utc::now();
        let exp = now + Duration::seconds(lifetime_seconds as i64);

        let claims = ClientCredentialsClaims {
            tenant_id: *tenant_id,
            iss: self.issuer.clone(),
            aud: client_id.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti: Uuid::new_v4().to_string(),
            scope: scope.to_string(),
            client_id: client_id.to_string(),
            token_type: "access_token".to_string(),
        };

        encode(&Header::default(), &claims, &self.encoding_key).map_err(|e| {
            ApiError::internal(format!("Failed to create client credentials token: {}", e))
        })
    }

    /// Validate an access token
    pub fn validate_access_token(&self, token: &str) -> Result<AccessTokenClaims, ApiError> {
        let mut validation = Validation::default();
        validation.set_issuer(&[&self.issuer]);
        validation.validate_exp = true;
        validation.validate_aud = false; // We validate audience manually if needed

        decode::<AccessTokenClaims>(token, &self.decoding_key, &validation)
            .map(|data| data.claims)
            .map_err(|e| ApiError::unauthorized(format!("Invalid token: {}", e)))
    }

    /// Validate a refresh token
    pub fn validate_refresh_token(&self, token: &str) -> Result<RefreshTokenClaims, ApiError> {
        let mut validation = Validation::default();
        validation.set_issuer(&[&self.issuer]);
        validation.validate_exp = true;
        validation.validate_aud = false; // Refresh tokens don't have audience

        decode::<RefreshTokenClaims>(token, &self.decoding_key, &validation)
            .map(|data| data.claims)
            .map_err(|e| ApiError::unauthorized(format!("Invalid refresh token: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> SecurityConfig {
        SecurityConfig {
            jwt_secret: "test-secret-key-for-testing-only".to_string(),
            jwt_issuer: "http://localhost:8080".to_string(),
            access_token_lifetime_seconds: 3600,
            refresh_token_lifetime_seconds: 86400,
            id_token_lifetime_seconds: 3600,
            authorization_code_lifetime_seconds: 300,
            encryption_key: "test-encryption-key-32-chars!!".to_string(),
        }
    }

    #[test]
    fn test_create_and_validate_access_token() {
        let service = JwtService::new(&test_config());
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let token = service
            .create_access_token(&user_id, &tenant_id, "test-client", "openid profile", 3600)
            .unwrap();

        let claims = service.validate_access_token(&token).unwrap();
        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.tenant_id, tenant_id);
        assert_eq!(claims.scope, "openid profile");
    }

    #[test]
    fn test_create_and_validate_refresh_token() {
        let service = JwtService::new(&test_config());
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let token = service
            .create_refresh_token(&user_id, &tenant_id, "test-client", "openid profile", 86400)
            .unwrap();

        let claims = service.validate_refresh_token(&token).unwrap();
        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.client_id, "test-client");
    }
}
