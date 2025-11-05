use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageCounter {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub metric: String,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub value: i64,
}
