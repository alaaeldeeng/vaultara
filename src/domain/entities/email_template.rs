//! Email Template entity for customizable email templates per tenant

use aide::OperationIo;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Email template entity
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, FromRow)]
pub struct EmailTemplate {
    pub id: Uuid,
    pub tenant_id: Uuid,

    /// Template type (e.g., "password_reset", "email_verification")
    pub template_type: String,

    /// Template name
    pub name: String,
    pub description: Option<String>,

    /// Template content
    pub subject: String,
    pub body_text: String,
    pub body_html: Option<String>,

    /// Available variables for documentation
    pub available_variables: serde_json::Value,

    /// Status
    pub is_active: bool,
    pub is_default: bool,

    /// Localization
    pub locale: String,

    /// Audit
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

impl EmailTemplate {
    /// Render the template with variables
    pub fn render(&self, vars: &std::collections::HashMap<String, String>) -> RenderedEmail {
        let mut subject = self.subject.clone();
        let mut body_text = self.body_text.clone();
        let mut body_html = self.body_html.clone();

        for (key, value) in vars {
            let placeholder = format!("{{{{{}}}}}", key); // {{key}}
            subject = subject.replace(&placeholder, value);
            body_text = body_text.replace(&placeholder, value);
            if let Some(html) = &body_html {
                body_html = Some(html.replace(&placeholder, value));
            }
        }

        RenderedEmail {
            subject,
            body_text,
            body_html,
        }
    }
}

/// Rendered email content
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RenderedEmail {
    pub subject: String,
    pub body_text: String,
    pub body_html: Option<String>,
}

/// Template types
pub mod template_types {
    pub const PASSWORD_RESET: &str = "password_reset";
    pub const EMAIL_VERIFICATION: &str = "email_verification";
    pub const WELCOME: &str = "welcome";
    pub const LOGIN_ALERT: &str = "login_alert";
    pub const MFA_ENABLED: &str = "mfa_enabled";
    pub const PASSWORD_CHANGED: &str = "password_changed";
    pub const ACCOUNT_LOCKED: &str = "account_locked";
    pub const INVITE_USER: &str = "invite_user";
}

/// Default templates
pub struct DefaultTemplates;

impl DefaultTemplates {
    /// Get default password reset template
    pub fn password_reset() -> (String, String, String) {
        let subject = "Reset Your Password".to_string();
        let body_text = r#"Hello {{user_name}},

You requested a password reset. Click the link below to reset your password:

{{reset_url}}

This link expires in {{expiry_hours}} hours.

If you didn't request this, please ignore this email.

- The {{app_name}} Team"#
            .to_string();

        let body_html = r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Password Reset</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #2563eb;">Reset Your Password</h2>
<p>Hello {{user_name}},</p>
<p>You requested a password reset. Click the button below to reset your password:</p>
<p style="text-align: center; margin: 30px 0;">
<a href="{{reset_url}}" style="background-color: #2563eb; color: white; padding: 12px 24px; text-decoration: none; border-radius: 4px; display: inline-block;">Reset Password</a>
</p>
<p>This link expires in {{expiry_hours}} hours.</p>
<p>If you didn't request this, please ignore this email.</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {{app_name}} Team</p>
</div>
</body>
</html>"#.to_string();

        (subject, body_text, body_html)
    }

    /// Get default email verification template
    pub fn email_verification() -> (String, String, String) {
        let subject = "Verify Your Email".to_string();
        let body_text = r#"Hello {{user_name}},

Please verify your email address by clicking the link below:

{{verify_url}}

This link expires in {{expiry_hours}} hours.

- The {{app_name}} Team"#
            .to_string();

        let body_html = r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Verify Email</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #2563eb;">Verify Your Email</h2>
<p>Hello {{user_name}},</p>
<p>Please verify your email address by clicking the button below:</p>
<p style="text-align: center; margin: 30px 0;">
<a href="{{verify_url}}" style="background-color: #2563eb; color: white; padding: 12px 24px; text-decoration: none; border-radius: 4px; display: inline-block;">Verify Email</a>
</p>
<p>This link expires in {{expiry_hours}} hours.</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {{app_name}} Team</p>
</div>
</body>
</html>"#.to_string();

        (subject, body_text, body_html)
    }

    /// Get default welcome template
    pub fn welcome() -> (String, String, String) {
        let subject = "Welcome to {{app_name}}".to_string();
        let body_text = r#"Welcome to {{app_name}}, {{user_name}}!

Your account has been created successfully.

Get started: {{login_url}}

- The {{app_name}} Team"#
            .to_string();

        let body_html = r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Welcome</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #2563eb;">Welcome to {{app_name}}!</h2>
<p>Hello {{user_name}},</p>
<p>Your account has been created successfully. You can now log in and start using the platform.</p>
<p style="text-align: center; margin: 30px 0;">
<a href="{{login_url}}" style="background-color: #2563eb; color: white; padding: 12px 24px; text-decoration: none; border-radius: 4px; display: inline-block;">Get Started</a>
</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {{app_name}} Team</p>
</div>
</body>
</html>"#.to_string();

        (subject, body_text, body_html)
    }

    /// Get default login alert template
    pub fn login_alert() -> (String, String, String) {
        let subject = "New Login Detected".to_string();
        let body_text = r#"New Login Detected

A new login was detected on your account:

Device: {{device}}
IP Address: {{ip_address}}
Time: {{login_time}}
Location: {{location}}

If this wasn't you, please change your password immediately.

- The {{app_name}} Team"#
            .to_string();

        let body_html = r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Login Alert</title></head>
<body style="font-family: Arial, sans-serif; line-height: 1.6; color: #333;">
<div style="max-width: 600px; margin: 0 auto; padding: 20px;">
<h2 style="color: #f59e0b;">New Login Detected</h2>
<p>A new login was detected on your account:</p>
<table style="width: 100%; border-collapse: collapse; margin: 20px 0;">
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>Device:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{{device}}</td></tr>
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>IP Address:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{{ip_address}}</td></tr>
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>Time:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{{login_time}}</td></tr>
<tr><td style="padding: 8px; border-bottom: 1px solid #eee;"><strong>Location:</strong></td><td style="padding: 8px; border-bottom: 1px solid #eee;">{{location}}</td></tr>
</table>
<p>If this wasn't you, please change your password immediately.</p>
<hr style="border: none; border-top: 1px solid #eee; margin: 20px 0;">
<p style="color: #666; font-size: 12px;">- The {{app_name}} Team</p>
</div>
</body>
</html>"#.to_string();

        (subject, body_text, body_html)
    }
}
