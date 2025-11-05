use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::{client::auth_method::AuthMethod, prelude::Versioned};

pub mod auth_method;
pub mod client_grant_type;
pub mod client_redirect_uri;
pub mod client_secret;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: Uuid,
    pub realm_id: Uuid,
    pub name: Option<String>,
    pub confidential: bool,
    pub token_endpoint_auth_method: AuthMethod,
    pub pkce_required: bool,
    pub jwks_uri: Option<String>,
    pub logo_uri: Option<String>,
    pub policy_uri: Option<String>,
    pub tos_uri: Option<String>,
    pub created_at: DateTime<Utc>,
    pub versioning: Versioned,
}
