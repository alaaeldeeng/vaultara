//! Tenant security configuration entity

use aide::OperationIo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Tenant security configuration
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Default)]
pub struct TenantSecurityConfig {
    /// Password rotation policy (0 = disabled)
    #[serde(default)]
    pub password_rotation_days: i32,

    /// Number of previous passwords to remember (0 = disabled)
    #[serde(default)]
    pub password_history_count: i32,

    /// Session idle timeout in minutes
    #[serde(default = "default_session_idle_timeout")]
    pub session_idle_timeout_minutes: i32,

    /// Session absolute timeout in hours
    #[serde(default = "default_session_absolute_timeout")]
    pub session_absolute_timeout_hours: i32,

    /// Maximum concurrent sessions per user (0 = unlimited)
    #[serde(default)]
    pub max_concurrent_sessions: i32,

    /// Require password change on first login
    #[serde(default)]
    pub require_password_change_on_first_login: bool,

    /// Account lockout threshold (number of failed attempts)
    #[serde(default = "default_lockout_threshold")]
    pub lockout_threshold: i32,

    /// Account lockout duration in minutes
    #[serde(default = "default_lockout_duration")]
    pub lockout_duration_minutes: i32,

    /// Social login re-authentication frequency in hours (0 = never)
    #[serde(default)]
    pub social_reauth_frequency_hours: i32,

    /// MFA grace period in days (0 = immediate)
    #[serde(default)]
    pub mfa_grace_period_days: i32,

    /// API rate limit per minute
    #[serde(default = "default_rate_limit")]
    pub api_rate_limit_per_minute: i32,

    /// Allowed IP ranges (CIDR notation)
    #[serde(default)]
    pub allowed_ip_ranges: Vec<String>,

    /// Blocked IP ranges (CIDR notation)
    #[serde(default)]
    pub blocked_ip_ranges: Vec<String>,

    /// Trusted proxy IPs
    #[serde(default)]
    pub trusted_proxies: Vec<String>,
}

fn default_session_idle_timeout() -> i32 {
    30
}
fn default_session_absolute_timeout() -> i32 {
    24
}
fn default_lockout_threshold() -> i32 {
    5
}
fn default_lockout_duration() -> i32 {
    30
}
fn default_rate_limit() -> i32 {
    1000
}

impl TenantSecurityConfig {
    /// Create default security configuration
    pub fn new() -> Self {
        Self {
            password_rotation_days: 0,
            password_history_count: 0,
            session_idle_timeout_minutes: 30,
            session_absolute_timeout_hours: 24,
            max_concurrent_sessions: 0,
            require_password_change_on_first_login: false,
            lockout_threshold: 5,
            lockout_duration_minutes: 30,
            social_reauth_frequency_hours: 0,
            mfa_grace_period_days: 0,
            api_rate_limit_per_minute: 1000,
            allowed_ip_ranges: Vec::new(),
            blocked_ip_ranges: Vec::new(),
            trusted_proxies: Vec::new(),
        }
    }

    /// Create strict security configuration
    pub fn strict() -> Self {
        Self {
            password_rotation_days: 90,
            password_history_count: 5,
            session_idle_timeout_minutes: 15,
            session_absolute_timeout_hours: 8,
            max_concurrent_sessions: 3,
            require_password_change_on_first_login: true,
            lockout_threshold: 3,
            lockout_duration_minutes: 60,
            social_reauth_frequency_hours: 24,
            mfa_grace_period_days: 0,
            api_rate_limit_per_minute: 100,
            allowed_ip_ranges: Vec::new(),
            blocked_ip_ranges: Vec::new(),
            trusted_proxies: Vec::new(),
        }
    }

    /// Check if an IP is allowed
    pub fn is_ip_allowed(&self, ip: &str) -> bool {
        // First check blocked list
        if !self.blocked_ip_ranges.is_empty() {
            for blocked in &self.blocked_ip_ranges {
                if ip_in_cidr(ip, blocked) {
                    return false;
                }
            }
        }

        // Then check allowed list (if specified)
        if !self.allowed_ip_ranges.is_empty() {
            return self
                .allowed_ip_ranges
                .iter()
                .any(|allowed| ip_in_cidr(ip, allowed));
        }

        true // No restrictions
    }

    /// Check if password rotation is required
    pub fn requires_password_rotation(&self, days_since_change: i32) -> bool {
        self.password_rotation_days > 0 && days_since_change >= self.password_rotation_days
    }

    /// Check if social re-auth is required
    pub fn requires_social_reauth(&self, hours_since_auth: i32) -> bool {
        self.social_reauth_frequency_hours > 0
            && hours_since_auth >= self.social_reauth_frequency_hours
    }
}

/// Check if an IP matches a CIDR range
/// Supports both IPv4 and IPv6
fn ip_in_cidr(ip: &str, cidr: &str) -> bool {
    if !cidr.contains('/') {
        return ip == cidr;
    }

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
