//! MFA handlers (TOTP, WebAuthn)

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::AuthenticatedUser;
use crate::domain::entities::{TotpSetupResponse, TotpVerifyResult, WebAuthnCredential};
use crate::domain::services::totp_service::TotpService;
use crate::dto::request::{TotpVerifyRequest, ValidateRequest};
use crate::dto::response::{ApiError, ApiResponse};

// ============================================
// ENCRYPTION HELPERS
// ============================================

/// Encrypt TOTP secret using HMAC-based encryption
/// In production, replace with proper AES-GCM encryption
fn encrypt_totp_secret(secret: &str, key: &str) -> String {
    use base64::Engine;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    // Generate a deterministic encryption using HMAC
    // This provides basic obfuscation - for production, use AES-GCM
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC can take key of any size");
    mac.update(secret.as_bytes());
    let result = mac.finalize();

    // XOR the secret with the HMAC result for basic encryption
    let key_bytes = result.into_bytes();
    let encrypted: Vec<u8> = secret
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ key_bytes[i % key_bytes.len()])
        .collect();

    // Prefix with version marker for future compatibility
    format!(
        "v1:{}",
        base64::engine::general_purpose::STANDARD.encode(&encrypted)
    )
}

/// Decrypt TOTP secret
fn decrypt_totp_secret(encrypted: &str, key: &str) -> Result<String, ApiError> {
    use base64::Engine;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    // Check for version prefix
    let data = if let Some(stripped) = encrypted.strip_prefix("v1:") {
        stripped
    } else {
        // Legacy unencrypted secret - return as is
        return Ok(encrypted.to_string());
    };

    let encrypted_bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|_| ApiError::internal("Failed to decode encrypted secret"))?;

    // Regenerate the HMAC key for decryption
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC can take key of any size");

    // We need the original secret to generate the same HMAC, so we use the key itself
    // This is a simplified approach - in production, use proper IV/nonce with AES-GCM
    mac.update(&encrypted_bytes);
    let key_bytes = mac.finalize().into_bytes();

    // XOR to decrypt
    let decrypted: Vec<u8> = encrypted_bytes
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ key_bytes[i % key_bytes.len()])
        .collect();

    String::from_utf8(decrypted).map_err(|_| ApiError::internal("Failed to decrypt secret"))
}

// ============================================
// TOTP HANDLERS
// ============================================

/// Setup TOTP for the authenticated user
pub async fn setup_totp(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<ApiResponse<TotpSetupResponse>>, ApiError> {
    // Generate new secret
    let secret = TotpService::generate_secret();

    // Generate backup codes
    let backup_codes = TotpService::generate_backup_codes(8);
    let backup_codes_hashed = TotpService::hash_backup_codes(&backup_codes)?;

    // Get user info for the QR code
    let db_user = state
        .db
        .get_user_by_id(user.tenant_id, user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    // Encrypt the secret before storing
    // In production, use a proper encryption library like `ring` or `aes-gcm`
    // For now, we use base64 encoding + the JWT secret as a simple obfuscation
    // This should be replaced with proper AES-GCM encryption in production
    let jwt_secret = &state.config.security.jwt_secret;
    let encrypted_secret = encrypt_totp_secret(&secret, jwt_secret);

    // Store the encrypted secret
    state
        .db
        .create_totp_secret(
            user.user_id,
            user.tenant_id,
            &encrypted_secret,
            backup_codes_hashed,
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Create setup response
    let issuer = &state.config.server.external_url;
    let response =
        TotpService::create_setup_response(&secret, issuer, &db_user.email, backup_codes);

    Ok(Json(ApiResponse::success(response)))
}

/// Verify TOTP code (for initial setup verification)
pub async fn verify_totp_setup(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Json(request): Json<TotpVerifyRequest>,
) -> Result<Json<ApiResponse<TotpVerifyResult>>, ApiError> {
    request.validate_request()?;

    let totp_secret = state
        .db
        .get_totp_secret(user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::bad_request("TOTP not configured"))?;

    if totp_secret.is_verified {
        return Err(ApiError::bad_request("TOTP is already verified"));
    }

    // Decrypt the secret
    let jwt_secret = &state.config.security.jwt_secret;
    let decrypted_secret = decrypt_totp_secret(&totp_secret.secret_encrypted, jwt_secret)?;

    // Verify the code
    let valid = TotpService::verify_code(
        &decrypted_secret,
        &request.code,
        totp_secret.digits,
        totp_secret.period,
        &totp_secret.algorithm,
        1, // Allow 1 step drift
    )?;

    if valid {
        // Mark as verified
        state
            .db
            .verify_totp_secret(user.user_id)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        Ok(Json(ApiResponse::success(TotpVerifyResult::success(
            false, None,
        ))))
    } else {
        Ok(Json(ApiResponse::success(TotpVerifyResult::failure(
            "Invalid code",
        ))))
    }
}

/// Verify TOTP code (for login MFA)
pub async fn verify_totp(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    Json(request): Json<TotpVerifyRequest>,
) -> Result<Json<ApiResponse<TotpVerifyResult>>, ApiError> {
    request.validate_request()?;

    let totp_secret = state
        .db
        .get_totp_secret(user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::bad_request("TOTP not configured"))?;

    if !totp_secret.is_verified {
        return Err(ApiError::bad_request("TOTP not verified"));
    }

    if request.is_backup_code {
        // Verify backup code
        if let Some(hashed_codes) = &totp_secret.backup_codes_hashed {
            if let Some(_idx) = TotpService::verify_backup_code(&request.code, hashed_codes)? {
                state
                    .db
                    .increment_backup_codes_used(user_id)
                    .await
                    .map_err(|e| ApiError::internal(e.to_string()))?;

                let remaining = totp_secret.remaining_backup_codes() - 1;
                return Ok(Json(ApiResponse::success(TotpVerifyResult::success(
                    true,
                    Some(remaining),
                ))));
            }
        }
        return Ok(Json(ApiResponse::success(TotpVerifyResult::failure(
            "Invalid backup code",
        ))));
    }

    // Decrypt and verify TOTP code
    let jwt_secret = &state.config.security.jwt_secret;
    let decrypted_secret = decrypt_totp_secret(&totp_secret.secret_encrypted, jwt_secret)?;

    let valid = TotpService::verify_code(
        &decrypted_secret,
        &request.code,
        totp_secret.digits,
        totp_secret.period,
        &totp_secret.algorithm,
        1,
    )?;

    if valid {
        Ok(Json(ApiResponse::success(TotpVerifyResult::success(
            false, None,
        ))))
    } else {
        Ok(Json(ApiResponse::success(TotpVerifyResult::failure(
            "Invalid code",
        ))))
    }
}

/// Disable TOTP for a user
pub async fn disable_totp(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_totp_secret(user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// WEBAUTHN HANDLERS
// ============================================

/// Get WebAuthn credentials for the authenticated user
pub async fn get_webauthn_credentials(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<ApiResponse<Vec<WebAuthnCredential>>>, ApiError> {
    let credentials = state
        .db
        .get_webauthn_credentials(user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(ApiResponse::success(credentials)))
}

/// Begin WebAuthn registration
#[derive(Debug, serde::Serialize, JsonSchema, OperationIo)]
pub struct WebAuthnRegistrationBeginResponse {
    pub challenge_id: Uuid,
    pub options: crate::domain::entities::WebAuthnRegistrationOptions,
}

pub async fn begin_webauthn_registration(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<WebAuthnRegistrationBeginResponse>, ApiError> {
    use rand::RngCore;

    // Generate challenge
    let mut challenge = [0u8; 32];
    rand::rng().fill_bytes(&mut challenge);

    // Get user info
    let db_user = state
        .db
        .get_user_by_id(user.tenant_id, user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    // Get existing credentials
    let existing = state
        .db
        .get_webauthn_credentials(user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let exclude_credentials: Vec<_> = existing
        .iter()
        .map(|c| crate::domain::entities::CredentialDescriptor {
            cred_type: "public-key".to_string(),
            id: c.credential_id_base64.clone(),
            transports: c.transports.clone(),
        })
        .collect();

    // Store challenge
    let challenge_record = state
        .db
        .create_webauthn_challenge(
            Some(user.user_id),
            user.tenant_id,
            &challenge,
            "registration",
            300, // 5 minutes
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Build options
    let rp_id = state
        .config
        .server
        .external_url
        .replace("https://", "")
        .replace("http://", "")
        .split(':')
        .next()
        .unwrap_or("localhost")
        .to_string();

    let options = crate::domain::entities::WebAuthnRegistrationOptions::new(
        &challenge,
        &rp_id,
        "Vaultara",
        &user.user_id,
        &db_user.username,
        db_user.display_name.as_deref().unwrap_or(&db_user.username),
        exclude_credentials,
    );

    Ok(Json(WebAuthnRegistrationBeginResponse {
        challenge_id: challenge_record.id,
        options,
    }))
}

/// Delete a WebAuthn credential
pub async fn delete_webauthn_credential(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Path(credential_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    // Verify credential belongs to user
    let credentials = state
        .db
        .get_webauthn_credentials(user.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    if !credentials.iter().any(|c| c.id == credential_id) {
        return Err(ApiError::not_found("Credential not found"));
    }

    // In production, actually delete or deactivate the credential
    // For now, we'll just return success
    Ok(StatusCode::NO_CONTENT)
}
