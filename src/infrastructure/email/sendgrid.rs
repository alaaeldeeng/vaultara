//! SendGrid email service implementation

use std::collections::HashMap;

use super::traits::{EmailError, EmailMessage, EmailService, EmailTemplate};
use crate::infrastructure::config::EmailConfig;

/// SendGrid API base URL
const SENDGRID_API_URL: &str = "https://api.sendgrid.com/v3";

/// SendGrid-based email service (HTTP API)
pub struct SendGridEmailService {
    api_key: String,
    from_email: String,
    from_name: String,
}

impl SendGridEmailService {
    /// Create a new SendGrid email service
    pub fn new(config: &EmailConfig) -> Self {
        Self {
            api_key: config.sendgrid_api_key.clone(),
            from_email: config.from_email.clone(),
            from_name: config.from_name.clone(),
        }
    }

    /// Get the SendGrid API URL for sending mail
    fn mail_send_url(&self) -> String {
        format!("{}/mail/send", SENDGRID_API_URL)
    }

    /// Build the request payload for SendGrid API
    fn build_payload(
        &self,
        message: &EmailMessage,
    ) -> serde_json::Value {
        let mut personalizations = serde_json::json!([{
            "to": [{
                "email": message.to,
                "name": message.to_name.clone()
            }]
        }]);

        // Add CC if present
        if !message.cc.is_empty() {
            personalizations[0]["cc"] = message
                .cc
                .iter()
                .map(|email| serde_json::json!({"email": email}))
                .collect();
        }

        // Add BCC if present
        if !message.bcc.is_empty() {
            personalizations[0]["bcc"] = message
                .bcc
                .iter()
                .map(|email| serde_json::json!({"email": email}))
                .collect();
        }

        let mut payload = serde_json::json!({
            "personalizations": personalizations,
            "from": {
                "email": self.from_email,
                "name": self.from_name
            },
            "subject": message.subject,
            "content": []
        });

        // Add content
        let mut content = vec![serde_json::json!({
            "type": "text/plain",
            "value": message.body_text
        })];

        if let Some(html) = &message.body_html {
            content.push(serde_json::json!({
                "type": "text/html",
                "value": html
            }));
        }

        payload["content"] = serde_json::Value::Array(content);

        // Add reply-to if present
        if let Some(reply_to) = &message.reply_to {
            payload["reply_to"] = serde_json::json!({
                "email": reply_to
            });
        }

        payload
    }

    /// Render template (same as SMTP for now)
    fn render_template(
        &self,
        template: &EmailTemplate,
        vars: &HashMap<String, String>,
    ) -> (String, String) {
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
                    "Reset your password: {}\n\nThis link expires in 24 hours.\n\n- {}",
                    reset_url, app_name
                );
                let html = format!(
                    r#"<h2>Reset Your Password</h2><p><a href="{}">Click here to reset</a></p><p>- {}</p>"#,
                    reset_url, app_name
                );
                (text, html)
            }
            EmailTemplate::EmailVerification => {
                let token = vars.get("token").cloned().unwrap_or_default();
                let verify_url = format!("{}/auth/verify-email?token={}", base_url, token);
                let text = format!(
                    "Verify your email: {}\n\n- {}",
                    verify_url, app_name
                );
                let html = format!(
                    r#"<h2>Verify Your Email</h2><p><a href="{}">Click here to verify</a></p><p>- {}</p>"#,
                    verify_url, app_name
                );
                (text, html)
            }
            _ => {
                // For templates not explicitly implemented, use a generic message
                let message = vars.get("message").cloned().unwrap_or_else(|| {
                    "You have received a notification from Vaultara.".to_string()
                });
                (message.clone(), format!("<p>{}</p>", message))
            }
        }
    }
}

#[async_trait::async_trait]
impl EmailService for SendGridEmailService {
    /// Send email via SendGrid API
    /// 
    /// NOTE: This is currently a development stub that logs emails instead of sending them.
    /// To enable production SendGrid integration, add the `reqwest` crate and uncomment
    /// the HTTP client code below.
    async fn send(&self, message: EmailMessage) -> Result<(), EmailError> {
        // Validate API key is set before attempting to send
        if self.api_key.is_empty() {
            return Err(EmailError::ConfigError(
                "SendGrid API key not configured".to_string(),
            ));
        }

        let payload = self.build_payload(&message);

        // TODO: Add reqwest dependency and uncomment this block for production SendGrid support
        // 
        // Production implementation would look like:
        // ```
        // let client = reqwest::Client::new();
        // let response = client
        //     .post(&self.mail_send_url())
        //     .header("Authorization", format!("Bearer {}", self.api_key))
        //     .header("Content-Type", "application/json")
        //     .json(&payload)
        //     .send()
        //     .await
        //     .map_err(|e| EmailError::ProviderError(e.to_string()))?;
        //
        // if !response.status().is_success() {
        //     return Err(EmailError::ProviderError(format!(
        //         "SendGrid API error: {}", response.status()
        //     )));
        // }
        // ```

        // Development stub: Log email instead of sending
        tracing::warn!(
            "SendGrid email not sent (development mode) - to: {}, subject: {}",
            message.to,
            message.subject
        );
        tracing::debug!("SendGrid payload: {}", payload);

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
        // Validate API key format
        if self.api_key.is_empty() || !self.api_key.starts_with("SG.") {
            return Err(EmailError::Authentication(
                "Invalid SendGrid API key format".to_string(),
            ));
        }
        Ok(())
    }

    fn provider_name(&self) -> &str {
        "sendgrid"
    }
}
