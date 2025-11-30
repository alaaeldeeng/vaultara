//! Email service module - abstracted email sending with multiple provider support

mod smtp;
mod sendgrid;
mod traits;

pub use smtp::SmtpEmailService;
pub use sendgrid::SendGridEmailService;
pub use traits::{EmailError, EmailMessage, EmailProvider, EmailService, EmailTemplate};

use std::sync::Arc;

/// Create an email service based on configuration
pub fn create_email_service(config: &super::config::EmailConfig) -> Arc<dyn EmailService> {
    match config.provider.as_str() {
        "sendgrid" => Arc::new(SendGridEmailService::new(config)),
        "smtp" | _ => Arc::new(SmtpEmailService::new(config)),
    }
}
