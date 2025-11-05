use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::tokens::jwk_use::JwkUse;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwkKey {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub use_: JwkUse,
    pub alg: Option<String>,
    pub kid: String,
    pub material_encrypted: Vec<u8>,
    pub not_before: Option<DateTime<Utc>>,
    pub not_after: Option<DateTime<Utc>>,
    pub rotated_from: Option<Uuid>,
    pub retired_at: Option<DateTime<Utc>>,
}
