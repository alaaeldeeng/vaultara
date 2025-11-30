//! Token service for generating and validating tokens

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::domain::services::password_service::generate_secure_token;

/// Token data for authorization codes
pub struct AuthorizationCode {
    pub code: String,
    pub code_hash: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// Token data for refresh tokens
pub struct RefreshTokenData {
    pub token: String,
    pub token_hash: String,
    pub family_id: Uuid,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// Generate an authorization code
pub fn generate_authorization_code(lifetime_seconds: i64) -> AuthorizationCode {
    let code = generate_secure_token(32);
    let code_hash = hash_token(&code);

    AuthorizationCode {
        code,
        code_hash,
        expires_at: Utc::now() + Duration::seconds(lifetime_seconds),
    }
}

/// Generate a refresh token
pub fn generate_refresh_token(lifetime_seconds: i64) -> RefreshTokenData {
    let token = generate_secure_token(48);
    let token_hash = hash_token(&token);

    RefreshTokenData {
        token,
        token_hash,
        family_id: Uuid::new_v4(),
        expires_at: Utc::now() + Duration::seconds(lifetime_seconds),
    }
}

/// Hash a token for storage
pub fn hash_token(token: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(token.as_bytes());
    hex::encode(hash)
}
