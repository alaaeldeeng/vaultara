//! Notification provider traits

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{PluginConfig, PluginResult};

/// Notification channel type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationChannel {
    /// SMS text message
    Sms,
    /// Email
    Email,
    /// Push notification
    Push,
    /// Slack
    Slack,
    /// Microsoft Teams
    Teams,
    /// Discord
    Discord,
    /// Webhook
    Webhook,
    /// Custom channel
    Custom,
}

/// Notification request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRequest {
    /// Recipient identifier (phone, email, user ID, etc.)
    pub recipient: String,
    /// Notification template/type
    pub template: String,
    /// Subject (for email)
    pub subject: Option<String>,
    /// Message body
    pub body: String,
    /// HTML body (for email)
    pub html_body: Option<String>,
    /// Template variables
    pub variables: HashMap<String, String>,
    /// Priority (0-10, higher = more important)
    pub priority: u8,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Notification response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationResponse {
    /// Whether notification was sent successfully
    pub success: bool,
    /// Message ID from provider
    pub message_id: Option<String>,
    /// Error message if failed
    pub error: Option<String>,
    /// Provider-specific response data
    pub provider_data: HashMap<String, serde_json::Value>,
}

impl NotificationResponse {
    /// Create a successful response
    pub fn success(message_id: String) -> Self {
        Self {
            success: true,
            message_id: Some(message_id),
            error: None,
            provider_data: HashMap::new(),
        }
    }

    /// Create a failed response
    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            success: false,
            message_id: None,
            error: Some(error.into()),
            provider_data: HashMap::new(),
        }
    }
}

/// Notification provider trait
pub trait NotificationProvider: Send + Sync {
    /// Provider name
    fn name(&self) -> &str;

    /// Display name
    fn display_name(&self) -> &str;

    /// Supported channels
    fn channels(&self) -> Vec<NotificationChannel>;

    /// Initialize the provider
    fn initialize(&mut self, config: PluginConfig) -> PluginResult<()>;

    /// Send a notification
    async fn send(&self, request: NotificationRequest) -> PluginResult<NotificationResponse>;

    /// Send a batch of notifications
    async fn send_batch(
        &self,
        requests: Vec<NotificationRequest>,
    ) -> PluginResult<Vec<NotificationResponse>> {
        let mut results = Vec::with_capacity(requests.len());
        for req in requests {
            results.push(self.send(req).await?);
        }
        Ok(results)
    }

    /// Get delivery status for a message
    async fn get_status(&self, message_id: &str) -> PluginResult<DeliveryStatus>;

    /// Test connection/credentials
    async fn test_connection(&self) -> PluginResult<bool>;
}

/// Delivery status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryStatus {
    /// Message ID
    pub message_id: String,
    /// Status
    pub status: DeliveryState,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Error details if failed
    pub error: Option<String>,
}

/// Delivery state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryState {
    /// Queued for delivery
    Pending,
    /// Sent to provider
    Sent,
    /// Delivered to recipient
    Delivered,
    /// Read by recipient
    Read,
    /// Failed to deliver
    Failed,
    /// Unknown status
    Unknown,
}

/// SMS provider trait (convenience trait)
pub trait SmsProvider: NotificationProvider {
    /// Send an OTP via SMS
    async fn send_otp(&self, phone: &str, code: &str) -> PluginResult<NotificationResponse> {
        self.send(NotificationRequest {
            recipient: phone.to_string(),
            template: "otp".to_string(),
            subject: None,
            body: format!("Your verification code is: {}", code),
            html_body: None,
            variables: [("code".to_string(), code.to_string())]
                .into_iter()
                .collect(),
            priority: 10,
            metadata: HashMap::new(),
        })
        .await
    }
}
