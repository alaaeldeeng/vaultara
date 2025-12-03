//! Password reset and email verification handlers

use std::collections::HashMap;

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use uuid::Uuid;

use crate::api::AppState;
use crate::domain::services::password_service::{generate_secure_token, hash_password};
use crate::dto::request::{
    EmailVerificationRequest, PasswordResetConfirmRequest, PasswordResetRequest,
    ResendVerificationEmailRequest, ValidateRequest,
};
use crate::dto::response::ApiError;
use crate::infrastructure::email::{EmailTemplate, create_email_service};

// ============================================
// PASSWORD RESET HANDLERS
// ============================================

/// Request a password reset
pub async fn request_password_reset(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<PasswordResetRequest>,
) -> Result<StatusCode, ApiError> {
    request.validate_request()?;

    // Find user by email
    let user = state
        .db
        .get_user_by_email(tenant_id, &request.email)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Always return success to prevent email enumeration
    if let Some(user) = user {
        // Generate reset token
        let token = generate_secure_token(32);

        // Store the token
        state
            .db
            .create_password_reset_token(
                user.id, tenant_id, &token, 24,   // 24 hours validity
                None, // ip_address - would come from request in production
                None, // user_agent - would come from request headers
            )
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        // Send email if email service is enabled
        if state.config.email.enabled {
            let email_service = create_email_service(&state.config.email);
            let mut vars = HashMap::new();
            vars.insert("token".to_string(), token.clone());
            vars.insert(
                "base_url".to_string(),
                state.config.server.external_url.clone(),
            );
            vars.insert("app_name".to_string(), "Vaultara".to_string());

            if let Err(e) = email_service
                .send_template(&user.email, EmailTemplate::PasswordReset, vars)
                .await
            {
                tracing::error!("Failed to send password reset email: {}", e);
                // Don't fail the request - log and continue
            }
        } else {
            // Log token for development
            tracing::info!(
                "Password reset requested for user {} ({}). Token: {}",
                user.id,
                user.email,
                token
            );
        }
    }

    Ok(StatusCode::OK)
}

/// Validate a password reset token
#[derive(Debug, serde::Serialize, JsonSchema, OperationIo)]
pub struct TokenValidationResponse {
    pub valid: bool,
    pub email: Option<String>,
}

pub async fn validate_reset_token(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<TokenValidationResponse>, ApiError> {
    let result = state
        .db
        .validate_password_reset_token(&token)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    if let Some((user_id, tenant_id)) = result {
        let user = state
            .db
            .get_user_by_id(tenant_id, user_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        return Ok(Json(TokenValidationResponse {
            valid: true,
            email: user.map(|u| u.email),
        }));
    }

    Ok(Json(TokenValidationResponse {
        valid: false,
        email: None,
    }))
}

/// Complete password reset
pub async fn complete_password_reset(
    State(state): State<AppState>,
    Json(request): Json<PasswordResetConfirmRequest>,
) -> Result<StatusCode, ApiError> {
    request.validate_request()?;

    // Hash the new password
    let password_hash = hash_password(&request.new_password)?;

    // Use the token and update password
    let success = state
        .db
        .use_password_reset_token(&request.token, &password_hash)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    if success {
        Ok(StatusCode::OK)
    } else {
        Err(ApiError::bad_request("Invalid or expired reset token"))
    }
}

// ============================================
// EMAIL VERIFICATION HANDLERS
// ============================================

/// Request email verification (resend)
pub async fn resend_verification_email(
    State(state): State<AppState>,
    Path((tenant_id, user_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ResendVerificationEmailRequest>,
) -> Result<StatusCode, ApiError> {
    let user = state
        .db
        .get_user_by_id(tenant_id, user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    if user.email_verified {
        return Err(ApiError::bad_request("Email already verified"));
    }

    let email = request.email.unwrap_or(user.email);

    // Generate verification token
    let token = generate_secure_token(32);

    // Store the token
    state
        .db
        .create_email_verification_token(
            user_id, tenant_id, &email, &token, 48, // 48 hours validity
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Send email if email service is enabled
    if state.config.email.enabled {
        let email_service = create_email_service(&state.config.email);
        let mut vars = HashMap::new();
        vars.insert("token".to_string(), token.clone());
        vars.insert(
            "base_url".to_string(),
            state.config.server.external_url.clone(),
        );
        vars.insert("app_name".to_string(), "Vaultara".to_string());

        if let Err(e) = email_service
            .send_template(&email, EmailTemplate::EmailVerification, vars)
            .await
        {
            tracing::error!("Failed to send verification email: {}", e);
        }
    } else {
        // Log token for development
        tracing::info!(
            "Email verification requested for user {} ({}). Token: {}",
            user_id,
            email,
            token
        );
    }

    Ok(StatusCode::OK)
}

/// Verify email with token
pub async fn verify_email(
    State(state): State<AppState>,
    Json(request): Json<EmailVerificationRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let result = state
        .db
        .verify_email_token(&request.token)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    if let Some((user_id, _tenant_id, email)) = result {
        Ok(Json(serde_json::json!({
            "success": true,
            "user_id": user_id.to_string(),
            "email": email
        })))
    } else {
        Err(ApiError::bad_request(
            "Invalid or expired verification token",
        ))
    }
}
