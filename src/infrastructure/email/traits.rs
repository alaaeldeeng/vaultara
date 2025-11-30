//! Email service traits and types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Email sending error types
#[derive(Debug, Error)]
pub enum EmailError {
    #[error("SMTP connection error: {0}")]
    SmtpConnection(String),
    
    #[error("Authentication failed: {0}")]
    Authentication(String),
    
    #[error("Invalid recipient: {0}")]
    InvalidRecipient(String),
    
    #[error("Template not found: {0}")]
    TemplateNotFound(String),
    
    #[error("Template rendering error: {0}")]
    TemplateRendering(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Provider error: {0}")]
    ProviderError(String),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
}

/// Email provider types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmailProvider {
    Smtp,
    SendGrid,
    Ses,
    Mailgun,
    Mock,
}

impl Default for EmailProvider {
    fn default() -> Self {
        Self::Smtp
    }
}

/// Email message structure
#[derive(Debug, Clone)]
pub struct EmailMessage {
    /// Recipient email address
    pub to: String,
    /// Recipient name (optional)
    pub to_name: Option<String>,
    /// Email subject
    pub subject: String,
    /// Plain text body
    pub body_text: String,
    /// HTML body (optional)
    pub body_html: Option<String>,
    /// Reply-to address (optional)
    pub reply_to: Option<String>,
    /// CC recipients
    pub cc: Vec<String>,
    /// BCC recipients
    pub bcc: Vec<String>,
    /// Custom headers
    pub headers: HashMap<String, String>,
    /// Template name for templated emails
    pub template: Option<String>,
    /// Template variables
    pub template_vars: HashMap<String, String>,
}

impl EmailMessage {
    /// Create a new email message
    pub fn new(to: impl Into<String>, subject: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            to: to.into(),
            to_name: None,
            subject: subject.into(),
            body_text: body.into(),
            body_html: None,
            reply_to: None,
            cc: Vec::new(),
            bcc: Vec::new(),
            headers: HashMap::new(),
            template: None,
            template_vars: HashMap::new(),
        }
    }

    /// Set the recipient name
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.to_name = Some(name.into());
        self
    }

    /// Set HTML body
    pub fn with_html(mut self, html: impl Into<String>) -> Self {
        self.body_html = Some(html.into());
        self
    }

    /// Set reply-to address
    pub fn with_reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// Add CC recipient
    pub fn with_cc(mut self, cc: impl Into<String>) -> Self {
        self.cc.push(cc.into());
        self
    }

    /// Set template
    pub fn with_template(mut self, template: impl Into<String>) -> Self {
        self.template = Some(template.into());
        self
    }

    /// Add template variable
    pub fn with_var(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.template_vars.insert(key.into(), value.into());
        self
    }
}

/// Email template types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailTemplate {
    PasswordReset,
    EmailVerification,
    WelcomeUser,
    MfaEnabled,
    LoginAlert,
    PasswordChanged,
    AccountLocked,
    InviteUser,
    Custom(String),
}

impl EmailTemplate {
    /// Get the template name
    pub fn name(&self) -> &str {
        match self {
            EmailTemplate::PasswordReset => "password_reset",
            EmailTemplate::EmailVerification => "email_verification",
            EmailTemplate::WelcomeUser => "welcome_user",
            EmailTemplate::MfaEnabled => "mfa_enabled",
            EmailTemplate::LoginAlert => "login_alert",
            EmailTemplate::PasswordChanged => "password_changed",
            EmailTemplate::AccountLocked => "account_locked",
            EmailTemplate::InviteUser => "invite_user",
            EmailTemplate::Custom(name) => name,
        }
    }

    /// Get default subject for template
    pub fn default_subject(&self) -> &str {
        match self {
            EmailTemplate::PasswordReset => "Reset Your Password",
            EmailTemplate::EmailVerification => "Verify Your Email",
            EmailTemplate::WelcomeUser => "Welcome to Vaultara",
            EmailTemplate::MfaEnabled => "Two-Factor Authentication Enabled",
            EmailTemplate::LoginAlert => "New Login Detected",
            EmailTemplate::PasswordChanged => "Password Changed Successfully",
            EmailTemplate::AccountLocked => "Account Locked",
            EmailTemplate::InviteUser => "You've Been Invited",
            EmailTemplate::Custom(_) => "Notification",
        }
    }
}

/// Email service trait - implement this for different email providers
/// Using async_trait for dyn compatibility
#[async_trait::async_trait]
pub trait EmailService: Send + Sync {
    /// Send a simple email
    async fn send(&self, message: EmailMessage) -> Result<(), EmailError>;

    /// Send a templated email
    async fn send_template(
        &self,
        to: &str,
        template: EmailTemplate,
        vars: HashMap<String, String>,
    ) -> Result<(), EmailError>;

    /// Test the connection
    async fn test_connection(&self) -> Result<(), EmailError>;

    /// Get provider name
    fn provider_name(&self) -> &str;
}
