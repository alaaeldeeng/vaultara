use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use serde_json::Value;
use uuid::Uuid;

use crate::prelude::Status;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalIdentity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider_id: Uuid,
    pub subject: String,
    pub email: Option<String>,
    pub raw_profile_json: Value,
    pub linked_at: DateTime<Utc>,
    pub unlinked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityProvider {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub typ: IdentityProviderType,
    pub name: String,
    pub config_json: Value,
    pub status: Status,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IdentityProviderType {
    Oidc,
    Saml,
    Ldap,
    Other(String),
}
