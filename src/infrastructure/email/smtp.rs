//! SMTP email service implementation

use std::collections::HashMap;
use std::time::Duration;

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, MultiPart, SinglePart, header::ContentType},
    transport::smtp::authentication::Credentials,
};

use super::traits::{EmailError, EmailMessage, EmailService, EmailTemplate};
use crate::infrastructure::config::EmailConfig;

/// SMTP-based email service
pub struct SmtpEmailService {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from_email: String,
    from_name: String,
}

impl SmtpEmailService {
    /// Create a new SMTP email service
    pub fn new(config: &EmailConfig) -> Self {
        let credentials =
            Credentials::new(config.smtp_username.clone(), config.smtp_password.clone());

        // Build transport with TLS if configured, otherwise use dangerous (plaintext) transport for local development only
        let transport = if config.smtp_tls {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.smtp_host)
                .expect("Failed to create TLS SMTP transport - check SMTP_HOST configuration")
                .port(config.smtp_port)
                .credentials(credentials)
                .timeout(Some(Duration::from_secs(30)))
                .build()
        } else {
            // WARNING: Only use this for local development with local mail servers
            tracing::warn!(
                "SMTP TLS is disabled - using plaintext connection. This should only be used for local development!"
            );
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.smtp_host)
                .port(config.smtp_port)
                .credentials(credentials)
                .timeout(Some(Duration::from_secs(30)))
                .build()
        };

        Self {
            transport,
            from_email: config.from_email.clone(),
            from_name: config.from_name.clone(),
        }
    }

    /// Build the from mailbox
    fn mailbox_from(&self) -> Result<Mailbox, EmailError> {
        format!("{} <{}>", self.from_name, self.from_email)
            .parse()
            .map_err(|e| EmailError::ConfigError(format!("Invalid from address: {}", e)))
    }

    /// Build a recipient mailbox
    fn to_mailbox(email: &str, name: Option<&str>) -> Result<Mailbox, EmailError> {
        let mailbox_str = match name {
            Some(n) => format!("{} <{}>", n, email),
            None => email.to_string(),
        };
        mailbox_str
            .parse()
            .map_err(|e| EmailError::InvalidRecipient(format!("{}: {}", email, e)))
    }

    /// Render template to HTML
    fn render_template(
        &self,
        template: &EmailTemplate,
        vars: &HashMap<String, String>,
    ) -> (String, String) {
        // Basic template rendering - in production, use a proper template engine
        let base_url = vars
            .get("base_url")
            .cloned()
            .unwrap_or_else(|| "https://vaultara.io".to_string());
        let app_name = vars
            .get("app_name")
            .cloned()
            .unwrap_or_else(|| "Vaultara".to_string());

        match template {
            EmailTemplate::PasswordReset => {
                let token = vars.get("token").cloned().unwrap_or_default();
                let reset_url = format!("{}/auth/reset-password?token={}", base_url, token);
                let text = format!(
                    "Hello,\n\nYou requested a password reset. Click the link below to reset your password:\n\n{}\n\nThis link expires in 24 hours.\n\nIf you didn't request this, please ignore this email.\n\n- The {} Team",
                    reset_url, app_name
                );
                let html = format!(
                    r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Password Reset</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #2563eb;">Reset Your Password</h2>
<p>Hello,</p>
<p>You requested a password reset. Click the button below to reset your password:</p>
<p style="text-align: center; margin: 30px 0;">
<a href="{}" style="background-color: #2563eb; color: white; padding: 12px 24px; text-decoration: none; border-radius: 4px; display: inline-block;">Reset Password</a>
</p>
<p>This link expires in 24 hours.</p>
<p>If you didn't request this, please ignore this email.</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {} Team</p>
</div>
</body>
</html>"#,
                    reset_url, app_name
                );
                (text, html)
            }
            EmailTemplate::EmailVerification => {
                let token = vars.get("token").cloned().unwrap_or_default();
                let verify_url = format!("{}/auth/verify-email?token={}", base_url, token);
                let text = format!(
                    "Hello,\n\nPlease verify your email address by clicking the link below:\n\n{}\n\nThis link expires in 48 hours.\n\n- The {} Team",
                    verify_url, app_name
                );
                let html = format!(
                    r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Verify Email</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #2563eb;">Verify Your Email</h2>
<p>Hello,</p>
<p>Please verify your email address by clicking the button below:</p>
<p style="text-align: center; margin: 30px 0;">
<a href="{}" style="background-color: #2563eb; color: white; padding: 12px 24px; text-decoration: none; border-radius: 4px; display: inline-block;">Verify Email</a>
</p>
<p>This link expires in 48 hours.</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {} Team</p>
</div>
</body>
</html>"#,
                    verify_url, app_name
                );
                (text, html)
            }
            EmailTemplate::WelcomeUser => {
                let username = vars.get("username").cloned().unwrap_or_default();
                let text = format!(
                    "Welcome to {}, {}!\n\nYour account has been created successfully.\n\nGet started: {}\n\n- The {} Team",
                    app_name, username, base_url, app_name
                );
                let html = format!(
                    r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Welcome</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #2563eb;">Welcome to {}!</h2>
<p>Hello {},</p>
<p>Your account has been created successfully. You can now log in and start using the platform.</p>
<p style="text-align: center; margin: 30px 0;">
<a href="{}" style="background-color: #2563eb; color: white; padding: 12px 24px; text-decoration: none; border-radius: 4px; display: inline-block;">Get Started</a>
</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {} Team</p>
</div>
</body>
</html>"#,
                    app_name, username, base_url, app_name
                );
                (text, html)
            }
            EmailTemplate::LoginAlert => {
                let ip = vars
                    .get("ip_address")
                    .cloned()
                    .unwrap_or_else(|| "Unknown".to_string());
                let device = vars
                    .get("device")
                    .cloned()
                    .unwrap_or_else(|| "Unknown device".to_string());
                let time = vars
                    .get("time")
                    .cloned()
                    .unwrap_or_else(|| "Just now".to_string());
                let text = format!(
                    "New Login Detected\n\nA new login was detected on your account:\n\nDevice: {}\nIP Address: {}\nTime: {}\n\nIf this wasn't you, please change your password immediately.\n\n- The {} Team",
                    device, ip, time, app_name
                );
                let html = format!(
                    r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Login Alert</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #f59e0b;">New Login Detected</h2>
<p>A new login was detected on your account:</p>
<table style="width: 100%; border-collapse: collapse; margin: 20px 0;">
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>Device:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{}</td></tr>
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>IP Address:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{}</td></tr>
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>Time:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{}</td></tr>
</table>
<p>If this wasn't you, please change your password immediately.</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {} Team</p>
</div>
</body>
</html>"#,
                    device, ip, time, app_name
                );
                (text, html)
            }
            _ => {
                // Generic template
                let message = vars
                    .get("message")
                    .cloned()
                    .unwrap_or_else(|| "You have a new notification.".to_string());
                (message.clone(), format!("<p>{}</p>", message))
            }
        }
    }
}

#[async_trait::async_trait]
impl EmailService for SmtpEmailService {
    async fn send(&self, message: EmailMessage) -> Result<(), EmailError> {
        let from = self.mailbox_from()?;
        let to = Self::to_mailbox(&message.to, message.to_name.as_deref())?;

        let mut email_builder = Message::builder()
            .from(from)
            .to(to)
            .subject(&message.subject);

        // Add reply-to if specified
        if let Some(reply_to) = &message.reply_to {
            email_builder = email_builder.reply_to(
                reply_to
                    .parse()
                    .map_err(|e| EmailError::ConfigError(format!("Invalid reply-to: {}", e)))?,
            );
        }

        // Add CC recipients
        for cc in &message.cc {
            email_builder = email_builder.cc(cc
                .parse()
                .map_err(|e| EmailError::InvalidRecipient(format!("Invalid CC: {}", e)))?);
        }

        // Add BCC recipients
        for bcc in &message.bcc {
            email_builder =
                email_builder
                    .bcc(bcc.parse().map_err(|e| {
                        EmailError::InvalidRecipient(format!("Invalid BCC: {}", e))
                    })?);
        }

        // Build message body
        let email = if let Some(html) = &message.body_html {
            email_builder
                .multipart(
                    MultiPart::alternative()
                        .singlepart(
                            SinglePart::builder()
                                .header(ContentType::TEXT_PLAIN)
                                .body(message.body_text.clone()),
                        )
                        .singlepart(
                            SinglePart::builder()
                                .header(ContentType::TEXT_HTML)
                                .body(html.clone()),
                        ),
                )
                .map_err(|e| EmailError::ProviderError(format!("Failed to build email: {}", e)))?
        } else {
            email_builder
                .body(message.body_text.clone())
                .map_err(|e| EmailError::ProviderError(format!("Failed to build email: {}", e)))?
        };

        self.transport
            .send(email)
            .await
            .map_err(|e| EmailError::SmtpConnection(e.to_string()))?;

        Ok(())
    }

    async fn send_template(
        &self,
        to: &str,
        template: EmailTemplate,
        vars: HashMap<String, String>,
    ) -> Result<(), EmailError> {
        let subject = template.default_subject();
        let (text, html) = self.render_template(&template, &vars);

        let message = EmailMessage::new(to, subject, text).with_html(html);

        self.send(message).await
    }

    async fn test_connection(&self) -> Result<(), EmailError> {
        self.transport
            .test_connection()
            .await
            .map_err(|e| EmailError::SmtpConnection(e.to_string()))?;
        Ok(())
    }

    fn provider_name(&self) -> &str {
        "smtp"
    }
}
