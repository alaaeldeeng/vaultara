use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::prelude::effect::Effect;

pub struct UserPermission {
    pub user_id: Uuid,
    pub permission_id: Uuid,
    pub effect: Effect,
    pub expires_at: Option<DateTime<Utc>>,
}
