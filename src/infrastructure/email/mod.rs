//! Email service module - abstracted email sending with generic SMTP support
//!
//! This module provides a unified interface for sending emails using SMTP.
//! All email providers (Gmail, Outlook, SendGrid, AWS SES, Mailgun, etc.)
//! can be configured through SMTP settings.

mod smtp;
mod traits;

pub use smtp::SmtpEmailService;
pub use traits::{EmailError, EmailMessage, EmailProvider, EmailService, EmailTemplate};

use std::sync::Arc;

/// Create an email service based on configuration
///
/// Uses generic SMTP for maximum compatibility with any email provider.
/// Configure your provider's SMTP settings in the environment:
/// - `SMTP_HOST`: SMTP server hostname (e.g., smtp.gmail.com, smtp.sendgrid.net)
/// - `SMTP_PORT`: SMTP port (typically 587 for TLS, 465 for SSL)
/// - `SMTP_USERNAME`: Authentication username
/// - `SMTP_PASSWORD`: Authentication password or API key
pub fn create_email_service(config: &super::config::EmailConfig) -> Arc<dyn EmailService> {
    Arc::new(SmtpEmailService::new(config))
}
