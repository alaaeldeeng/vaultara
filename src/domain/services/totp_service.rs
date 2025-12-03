//! TOTP (Time-based One-Time Password) service

use chrono::Utc;
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::domain::entities::TotpSetupResponse;
use crate::domain::services::password_service::{
    generate_secure_token, hash_password, verify_password,
};
use crate::dto::response::ApiError;

type HmacSha1 = Hmac<sha1::Sha1>;
type HmacSha256 = Hmac<Sha256>;

/// TOTP service for MFA
pub struct TotpService;

impl TotpService {
    /// Generate a new TOTP secret
    pub fn generate_secret() -> String {
        let mut bytes = [0u8; 20];
        rand::RngCore::fill_bytes(&mut rand::rng(), &mut bytes);

        // Base32 encode for TOTP compatibility
        Self::base32_encode(&bytes)
    }

    /// Base32 encode bytes
    fn base32_encode(data: &[u8]) -> String {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let mut result = String::new();

        for chunk in data.chunks(5) {
            let mut buffer = [0u8; 8];
            let chunk_len = chunk.len();

            // Handle partial chunks
            let mut padded = [0u8; 5];
            padded[..chunk_len].copy_from_slice(chunk);

            // Convert 5 bytes to 8 base32 characters
            buffer[0] = ALPHABET[(padded[0] >> 3) as usize];
            buffer[1] = ALPHABET[((padded[0] & 0x07) << 2 | padded[1] >> 6) as usize];
            buffer[2] = ALPHABET[((padded[1] & 0x3F) >> 1) as usize];
            buffer[3] = ALPHABET[((padded[1] & 0x01) << 4 | padded[2] >> 4) as usize];
            buffer[4] = ALPHABET[((padded[2] & 0x0F) << 1 | padded[3] >> 7) as usize];
            buffer[5] = ALPHABET[((padded[3] & 0x7F) >> 2) as usize];
            buffer[6] = ALPHABET[((padded[3] & 0x03) << 3 | padded[4] >> 5) as usize];
            buffer[7] = ALPHABET[(padded[4] & 0x1F) as usize];

            // Add characters based on chunk length
            let chars_to_add = match chunk_len {
                1 => 2,
                2 => 4,
                3 => 5,
                4 => 7,
                5 => 8,
                _ => 0,
            };

            for c in buffer.iter().take(chars_to_add) {
                result.push(*c as char);
            }
        }

        result
    }

    /// Base32 decode string
    fn base32_decode(data: &str) -> Result<Vec<u8>, ApiError> {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

        let data = data.to_uppercase().replace(' ', "");
        let mut result = Vec::new();
        let mut buffer = 0u64;
        let mut bits = 0;

        for c in data.chars() {
            let value = ALPHABET
                .iter()
                .position(|&x| x == c as u8)
                .ok_or_else(|| ApiError::bad_request("Invalid base32 character"))?;

            buffer = (buffer << 5) | value as u64;
            bits += 5;

            while bits >= 8 {
                bits -= 8;
                result.push((buffer >> bits) as u8);
            }
        }

        Ok(result)
    }

    /// Generate TOTP code
    pub fn generate_code(
        secret: &str,
        time: i64,
        digits: i32,
        period: i32,
        algorithm: &str,
    ) -> Result<String, ApiError> {
        let secret_bytes = Self::base32_decode(secret)?;
        let counter = (time / period as i64) as u64;
        let counter_bytes = counter.to_be_bytes();

        let hash = match algorithm.to_uppercase().as_str() {
            "SHA1" => {
                let mut mac = HmacSha1::new_from_slice(&secret_bytes)
                    .map_err(|e| ApiError::internal(format!("HMAC error: {}", e)))?;
                mac.update(&counter_bytes);
                mac.finalize().into_bytes().to_vec()
            }
            "SHA256" => {
                let mut mac = HmacSha256::new_from_slice(&secret_bytes)
                    .map_err(|e| ApiError::internal(format!("HMAC error: {}", e)))?;
                mac.update(&counter_bytes);
                mac.finalize().into_bytes().to_vec()
            }
            _ => return Err(ApiError::bad_request("Unsupported algorithm")),
        };

        // Dynamic truncation
        let offset = (hash.last().unwrap_or(&0) & 0x0F) as usize;
        let binary = ((hash[offset] & 0x7F) as u32) << 24
            | (hash[offset + 1] as u32) << 16
            | (hash[offset + 2] as u32) << 8
            | (hash[offset + 3] as u32);

        let code = binary % 10u32.pow(digits as u32);
        Ok(format!("{:0>width$}", code, width = digits as usize))
    }

    /// Verify TOTP code with time drift tolerance
    pub fn verify_code(
        secret: &str,
        code: &str,
        digits: i32,
        period: i32,
        algorithm: &str,
        drift_tolerance: i32,
    ) -> Result<bool, ApiError> {
        let now = Utc::now().timestamp();

        for i in -drift_tolerance..=drift_tolerance {
            let time = now + (i * period) as i64;
            let expected = Self::generate_code(secret, time, digits, period, algorithm)?;
            if expected == code {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// Generate backup codes
    pub fn generate_backup_codes(count: usize) -> Vec<String> {
        (0..count)
            .map(|_| {
                let code = generate_secure_token(6);
                // Format as XXXX-XXXX for readability
                format!("{}-{}", &code[..4], &code[4..8])
            })
            .collect()
    }

    /// Hash backup codes for storage
    pub fn hash_backup_codes(codes: &[String]) -> Result<Vec<String>, ApiError> {
        codes
            .iter()
            .map(|code| hash_password(&code.replace('-', "")))
            .collect()
    }

    /// Verify a backup code
    pub fn verify_backup_code(
        code: &str,
        hashed_codes: &[String],
    ) -> Result<Option<usize>, ApiError> {
        let clean_code = code.replace('-', "");

        for (idx, hash) in hashed_codes.iter().enumerate() {
            if verify_password(&clean_code, hash)? {
                return Ok(Some(idx));
            }
        }

        Ok(None)
    }

    /// Create setup response for new TOTP
    pub fn create_setup_response(
        secret: &str,
        issuer: &str,
        account_name: &str,
        backup_codes: Vec<String>,
    ) -> TotpSetupResponse {
        TotpSetupResponse::new(secret, issuer, account_name, "SHA1", 6, 30, backup_codes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_secret() {
        let secret = TotpService::generate_secret();
        assert!(!secret.is_empty());
        // Secret should be base32 encoded
        assert!(
            secret
                .chars()
                .all(|c| c.is_alphanumeric() && c.is_uppercase() || c.is_numeric())
        );
    }

    #[test]
    fn test_generate_and_verify_code() {
        let secret = TotpService::generate_secret();
        let now = Utc::now().timestamp();

        let code = TotpService::generate_code(&secret, now, 6, 30, "SHA1").unwrap();
        assert_eq!(code.len(), 6);

        let verified = TotpService::verify_code(&secret, &code, 6, 30, "SHA1", 1).unwrap();
        assert!(verified);
    }

    #[test]
    fn test_backup_codes() {
        let codes = TotpService::generate_backup_codes(8);
        assert_eq!(codes.len(), 8);

        let hashed = TotpService::hash_backup_codes(&codes).unwrap();
        assert_eq!(hashed.len(), 8);

        let idx = TotpService::verify_backup_code(&codes[0], &hashed).unwrap();
        assert_eq!(idx, Some(0));

        let idx = TotpService::verify_backup_code("invalid", &hashed).unwrap();
        assert_eq!(idx, None);
    }
}
