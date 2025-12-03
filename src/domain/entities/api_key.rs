//! API Key entity for SDK/integration authentication

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// API Key entity for programmatic access
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct ApiKey {
    pub id: Uuid,
    pub tenant_id: Uuid,

    /// Display name
    pub name: String,
    pub description: Option<String>,

    /// Key prefix for display (e.g., "vlt_abc...")
    pub key_prefix: String,

    /// Hashed key value (never exposed)
    #[serde(skip_serializing)]
    pub key_hash: String,

    /// Allowed scopes
    pub scopes: Option<Vec<String>>,

    /// Resource patterns this key can access
    pub allowed_resources: Option<Vec<String>>,

    /// Rate limiting
    pub rate_limit_per_minute: i32,
    pub rate_limit_per_hour: i32,

    /// IP restrictions
    pub allowed_ips: Option<Vec<String>>,

    /// Expiration
    pub expires_at: Option<DateTime<Utc>>,

    /// Status
    pub is_enabled: bool,
    pub last_used_at: Option<DateTime<Utc>>,
    pub use_count: i64,

    /// Audit
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub revoked_by: Option<Uuid>,
    pub revoke_reason: Option<String>,
}

impl ApiKey {
    /// Check if the API key is valid
    pub fn is_valid(&self) -> bool {
        if !self.is_enabled || self.deleted_at.is_some() || self.revoked_at.is_some() {
            return false;
        }

        if let Some(expires_at) = self.expires_at
            && expires_at < Utc::now()
        {
            return false;
        }

        true
    }

    /// Check if IP is allowed
    pub fn is_ip_allowed(&self, ip: &str) -> bool {
        match &self.allowed_ips {
            Some(allowed) if !allowed.is_empty() => {
                // Use proper CIDR matching
                allowed.iter().any(|allowed_ip| {
                    if allowed_ip.contains('/') {
                        Self::ip_in_cidr(ip, allowed_ip)
                    } else {
                        ip == allowed_ip
                    }
                })
            }
            _ => true, // No restrictions
        }
    }

    /// Check if an IP matches a CIDR range
    fn ip_in_cidr(ip: &str, cidr: &str) -> bool {
        // Parse the IP address
        let ip_addr: std::net::IpAddr = match ip.parse() {
            Ok(addr) => addr,
            Err(_) => return false,
        };

        // Split CIDR into network and prefix
        let parts: Vec<&str> = cidr.split('/').collect();
        if parts.len() != 2 {
            return false;
        }

        let network_str = parts[0];
        let prefix_len: u8 = match parts[1].parse() {
            Ok(len) => len,
            Err(_) => return false,
        };

        let network_addr: std::net::IpAddr = match network_str.parse() {
            Ok(addr) => addr,
            Err(_) => return false,
        };

        // Check IP types match and perform CIDR comparison
        match (ip_addr, network_addr) {
            (std::net::IpAddr::V4(ip), std::net::IpAddr::V4(network)) => {
                if prefix_len > 32 {
                    return false;
                }
                let ip_bits = u32::from(ip);
                let network_bits = u32::from(network);
                let mask = if prefix_len == 0 {
                    0
                } else {
                    !0u32 << (32 - prefix_len)
                };
                (ip_bits & mask) == (network_bits & mask)
            }
            (std::net::IpAddr::V6(ip), std::net::IpAddr::V6(network)) => {
                if prefix_len > 128 {
                    return false;
                }
                let ip_bits = u128::from(ip);
                let network_bits = u128::from(network);
                let mask = if prefix_len == 0 {
                    0
                } else {
                    !0u128 << (128 - prefix_len)
                };
                (ip_bits & mask) == (network_bits & mask)
            }
            _ => false, // IPv4 vs IPv6 mismatch
        }
    }

    /// Check if scope is allowed
    pub fn has_scope(&self, scope: &str) -> bool {
        match &self.scopes {
            Some(scopes) if !scopes.is_empty() => scopes.iter().any(|s| s == scope || s == "*"),
            _ => true, // No restrictions = all scopes
        }
    }

    /// Generate display key (for showing to user)
    pub fn display_key(&self) -> String {
        format!("{}...", self.key_prefix)
    }
}

/// API Key with secret (only returned on creation)
#[derive(Debug, Clone, Serialize, JsonSchema, OperationIo)]
pub struct ApiKeyWithSecret {
    pub api_key: ApiKey,
    pub secret: String,
}
