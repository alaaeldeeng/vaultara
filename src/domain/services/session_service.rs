//! Session service for cross-domain session management

use uuid::Uuid;

use crate::domain::entities::{GlobalSession, MfaType, SessionValidation};
use crate::domain::services::password_service::generate_secure_token;
use crate::dto::response::ApiError;
use crate::infrastructure::database::Database;

/// Global session service for cross-domain authentication
pub struct SessionService {
    db: Database,
}

impl SessionService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Create a new global session
    pub async fn create_global_session(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        origin_domain: &str,
        allowed_domains: Vec<String>,
        user_agent: Option<&str>,
        ip_address: Option<&str>,
        lifetime_hours: i32,
    ) -> Result<(GlobalSession, String), ApiError> {
        let session_token = generate_secure_token(64);

        let session = self
            .db
            .create_global_session(
                user_id,
                tenant_id,
                &session_token,
                origin_domain,
                allowed_domains,
                user_agent,
                ip_address,
                lifetime_hours,
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok((session, session_token))
    }

    /// Validate a global session token
    pub async fn validate_session(
        &self,
        session_token: &str,
        domain: &str,
        require_mfa: bool,
    ) -> Result<SessionValidation, ApiError> {
        let session = self
            .db
            .get_global_session_by_token(session_token)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        let session = match session {
            Some(s) => s,
            None => return Ok(SessionValidation::invalid("Session not found")),
        };

        if !session.is_valid() {
            return Ok(SessionValidation::invalid("Session expired or inactive"));
        }

        if !session.is_domain_allowed(domain) {
            return Ok(SessionValidation::invalid(
                "Domain not allowed for this session",
            ));
        }

        if session.requires_mfa_verification(require_mfa) {
            return Ok(SessionValidation::requires_mfa(&session));
        }

        // Update last activity
        self.db
            .update_session_activity(session.id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(SessionValidation::valid(&session))
    }

    /// Create a one-time domain transfer token
    pub async fn create_domain_transfer_token(
        &self,
        session_token: &str,
        target_domain: &str,
    ) -> Result<String, ApiError> {
        let session = self
            .db
            .get_global_session_by_token(session_token)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::unauthorized("Session not found"))?;

        if !session.is_valid() {
            return Err(ApiError::unauthorized("Session expired"));
        }

        if !session.is_domain_allowed(target_domain) {
            return Err(ApiError::forbidden(
                "Domain not allowed for session transfer",
            ));
        }

        let token = generate_secure_token(32);

        self.db
            .create_domain_session_token(
                session.id,
                &token,
                target_domain,
                60, // 1 minute validity
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(token)
    }

    /// Redeem a domain transfer token
    pub async fn redeem_domain_transfer_token(
        &self,
        token: &str,
        domain: &str,
    ) -> Result<GlobalSession, ApiError> {
        let domain_token = self
            .db
            .get_domain_session_token(token)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::unauthorized("Invalid transfer token"))?;

        if !domain_token.is_valid() {
            return Err(ApiError::unauthorized(
                "Transfer token expired or already used",
            ));
        }

        if domain_token.target_domain != domain {
            return Err(ApiError::forbidden("Token not valid for this domain"));
        }

        // Mark token as used
        self.db
            .mark_domain_token_used(domain_token.id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Get the parent session
        let session = self
            .db
            .get_global_session_by_id(domain_token.global_session_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?
            .ok_or_else(|| ApiError::unauthorized("Session not found"))?;

        if !session.is_valid() {
            return Err(ApiError::unauthorized("Session expired"));
        }

        Ok(session)
    }

    /// Mark MFA as verified for session
    pub async fn verify_mfa(&self, session_id: Uuid, mfa_method: MfaType) -> Result<(), ApiError> {
        self.db
            .update_session_mfa(session_id, mfa_method)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }

    /// End a global session
    pub async fn end_session(&self, session_token: &str) -> Result<(), ApiError> {
        self.db
            .end_global_session(session_token)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }

    /// End all sessions for a user
    pub async fn end_all_user_sessions(&self, user_id: Uuid) -> Result<(), ApiError> {
        self.db
            .end_user_global_sessions(user_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }

    /// Get active sessions for user
    pub async fn get_user_sessions(&self, user_id: Uuid) -> Result<Vec<GlobalSession>, ApiError> {
        self.db
            .get_user_global_sessions(user_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))
    }
}

/// Generate domain transfer URL
pub fn generate_transfer_url(base_url: &str, token: &str) -> String {
    format!("{}?transfer_token={}", base_url, urlencoding::encode(token))
}
