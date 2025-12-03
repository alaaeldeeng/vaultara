//! Application configuration

use serde::Deserialize;
use std::env;

/// Main application configuration
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub security: SecurityConfig,
    pub email: EmailConfig,
    pub metrics: MetricsConfig,
}

/// Server configuration
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub external_url: String,
}

/// Database configuration
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

/// Security configuration
#[derive(Debug, Clone, Deserialize)]
pub struct SecurityConfig {
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub access_token_lifetime_seconds: i32,
    pub refresh_token_lifetime_seconds: i32,
    pub id_token_lifetime_seconds: i32,
    pub authorization_code_lifetime_seconds: i32,
    /// Encryption key for sensitive data (TOTP secrets, etc.)
    pub encryption_key: String,
}

/// Email service configuration
///
/// Vaultara uses generic SMTP for email delivery, making it compatible
/// with any email provider (Gmail, Outlook, SendGrid, AWS SES, Mailgun, etc.)
#[derive(Debug, Clone, Deserialize)]
pub struct EmailConfig {
    /// From email address
    pub from_email: String,
    /// From display name
    pub from_name: String,
    /// SMTP host (e.g., smtp.gmail.com, smtp.sendgrid.net, email-smtp.us-east-1.amazonaws.com)
    pub smtp_host: String,
    /// SMTP port (typically 587 for TLS, 465 for SSL, 25 for plain)
    pub smtp_port: u16,
    /// SMTP username (for SendGrid, use "apikey")
    pub smtp_username: String,
    /// SMTP password (or API key for services like SendGrid)
    pub smtp_password: String,
    /// SMTP use TLS (recommended for security)
    pub smtp_tls: bool,
    /// Enable email sending (false = log only)
    pub enabled: bool,
}

/// Metrics configuration
#[derive(Debug, Clone, Deserialize)]
pub struct MetricsConfig {
    /// Enable metrics endpoint
    pub enabled: bool,
    /// Metrics endpoint path
    pub path: String,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> anyhow::Result<Self> {
        let server = ServerConfig {
            host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()?,
            external_url: env::var("EXTERNAL_URL")
                .unwrap_or_else(|_| "http://localhost:8080".to_string()),
        };

        let database = DatabaseConfig {
            url: env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://postgres:postgres@localhost:5432/vaultara".to_string()
            }),
            max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
            min_connections: env::var("DATABASE_MIN_CONNECTIONS")
                .unwrap_or_else(|_| "1".to_string())
                .parse()?,
        };

        let security = SecurityConfig {
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "change-me-in-production-this-is-not-secure".to_string()),
            jwt_issuer: env::var("JWT_ISSUER").unwrap_or_else(|_| server.external_url.clone()),
            access_token_lifetime_seconds: env::var("ACCESS_TOKEN_LIFETIME")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()?,
            refresh_token_lifetime_seconds: env::var("REFRESH_TOKEN_LIFETIME")
                .unwrap_or_else(|_| "86400".to_string())
                .parse()?,
            id_token_lifetime_seconds: env::var("ID_TOKEN_LIFETIME")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()?,
            authorization_code_lifetime_seconds: env::var("AUTHORIZATION_CODE_LIFETIME")
                .unwrap_or_else(|_| "300".to_string())
                .parse()?,
            encryption_key: env::var("ENCRYPTION_KEY")
                .unwrap_or_else(|_| "change-me-in-production-32-chars".to_string()),
        };

        let email = EmailConfig {
            from_email: env::var("EMAIL_FROM_ADDRESS")
                .unwrap_or_else(|_| "noreply@vaultara.local".to_string()),
            from_name: env::var("EMAIL_FROM_NAME").unwrap_or_else(|_| "Vaultara".to_string()),
            smtp_host: env::var("SMTP_HOST").unwrap_or_else(|_| "localhost".to_string()),
            smtp_port: env::var("SMTP_PORT")
                .unwrap_or_else(|_| "587".to_string())
                .parse()?,
            smtp_username: env::var("SMTP_USERNAME").unwrap_or_default(),
            smtp_password: env::var("SMTP_PASSWORD").unwrap_or_default(),
            smtp_tls: env::var("SMTP_TLS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            enabled: env::var("EMAIL_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse()?,
        };

        let metrics = MetricsConfig {
            enabled: env::var("METRICS_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            path: env::var("METRICS_PATH").unwrap_or_else(|_| "/metrics".to_string()),
        };

        Ok(Self {
            server,
            database,
            security,
            email,
            metrics,
        })
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::from_env().expect("Failed to load configuration")
    }
}
