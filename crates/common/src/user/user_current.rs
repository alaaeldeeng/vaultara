use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::status::Status;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCurrent {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub username: String,
    pub email: String,
    pub phone: Option<String>,
    pub email_verified: bool,
    pub phone_verified: bool,
    pub status: Status,
    pub last_login_at: Option<DateTime<Utc>>,
}
