//! WebAuthn credential entity

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// WebAuthn credential
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, FromRow)]
pub struct WebAuthnCredential {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tenant_id: Uuid,

    // Credential info
    #[serde(skip_serializing)]
    pub credential_id: Vec<u8>,
    pub credential_id_base64: String,
    #[serde(skip_serializing)]
    pub public_key: Vec<u8>,
    pub public_key_algorithm: i32,

    // Counter
    pub counter: i32,

    // Device info
    pub device_name: Option<String>,
    pub device_type: Option<String>,
    pub transports: Option<Vec<String>>,

    // Attestation
    #[serde(skip_serializing)]
    pub aaguid: Option<Vec<u8>>,
    pub attestation_format: Option<String>,

    // Status
    pub is_active: bool,
    pub last_used_at: Option<DateTime<Utc>>,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WebAuthnCredential {
    /// Check if credential is usable
    pub fn is_usable(&self) -> bool {
        self.is_active
    }
}

/// WebAuthn challenge
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize, FromRow)]
pub struct WebAuthnChallenge {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub tenant_id: Uuid,

    #[serde(skip_serializing)]
    pub challenge: Vec<u8>,
    pub challenge_type: String,

    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,

    pub created_at: DateTime<Utc>,
}

impl WebAuthnChallenge {
    /// Check if challenge is valid
    pub fn is_valid(&self) -> bool {
        self.used_at.is_none() && self.expires_at > Utc::now()
    }
}

/// WebAuthn registration options (for client)
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct WebAuthnRegistrationOptions {
    pub challenge: String, // base64url encoded
    pub rp: RelyingParty,
    pub user: WebAuthnUser,
    pub pubkey_cred_params: Vec<PubKeyCredParam>,
    pub timeout: u32,
    pub attestation: String,
    pub authenticator_selection: AuthenticatorSelection,
    pub exclude_credentials: Vec<CredentialDescriptor>,
}

/// WebAuthn authentication options (for client)
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct WebAuthnAuthenticationOptions {
    pub challenge: String, // base64url encoded
    pub timeout: u32,
    pub rp_id: String,
    pub allow_credentials: Vec<CredentialDescriptor>,
    pub user_verification: String,
}

/// Relying Party
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct RelyingParty {
    pub id: String,
    pub name: String,
}

/// WebAuthn user info
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct WebAuthnUser {
    pub id: String, // base64url encoded user ID
    pub name: String,
    pub display_name: String,
}

/// Public key credential parameters
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct PubKeyCredParam {
    #[serde(rename = "type")]
    pub cred_type: String,
    pub alg: i32,
}

/// Authenticator selection criteria
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct AuthenticatorSelection {
    pub authenticator_attachment: Option<String>,
    pub resident_key: String,
    pub user_verification: String,
}

/// Credential descriptor
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo, Deserialize)]
pub struct CredentialDescriptor {
    #[serde(rename = "type")]
    pub cred_type: String,
    pub id: String, // base64url encoded
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transports: Option<Vec<String>>,
}

impl Default for AuthenticatorSelection {
    fn default() -> Self {
        Self {
            authenticator_attachment: None,
            resident_key: "preferred".to_string(),
            user_verification: "preferred".to_string(),
        }
    }
}

impl WebAuthnRegistrationOptions {
    /// Create default registration options
    pub fn new(
        challenge: &[u8],
        rp_id: &str,
        rp_name: &str,
        user_id: &Uuid,
        user_name: &str,
        user_display_name: &str,
        existing_credentials: Vec<CredentialDescriptor>,
    ) -> Self {
        use base64::Engine;
        let challenge_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge);
        let user_id_b64 =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(user_id.as_bytes());

        Self {
            challenge: challenge_b64,
            rp: RelyingParty {
                id: rp_id.to_string(),
                name: rp_name.to_string(),
            },
            user: WebAuthnUser {
                id: user_id_b64,
                name: user_name.to_string(),
                display_name: user_display_name.to_string(),
            },
            pubkey_cred_params: vec![
                PubKeyCredParam {
                    cred_type: "public-key".to_string(),
                    alg: -7,
                }, // ES256
                PubKeyCredParam {
                    cred_type: "public-key".to_string(),
                    alg: -257,
                }, // RS256
            ],
            timeout: 60000, // 1 minute
            attestation: "none".to_string(),
            authenticator_selection: AuthenticatorSelection::default(),
            exclude_credentials: existing_credentials,
        }
    }
}

impl WebAuthnAuthenticationOptions {
    /// Create default authentication options
    pub fn new(challenge: &[u8], rp_id: &str, credentials: Vec<CredentialDescriptor>) -> Self {
        use base64::Engine;
        let challenge_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge);

        Self {
            challenge: challenge_b64,
            timeout: 60000,
            rp_id: rp_id.to_string(),
            allow_credentials: credentials,
            user_verification: "preferred".to_string(),
        }
    }
}
