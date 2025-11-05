pub mod status;
pub mod versioned;

pub mod tenancy {
    pub mod tenant;
    pub mod tenant_setting;
}

pub mod realm {
    pub mod realm;
}

pub mod user {
    pub mod user;
    pub mod user_profile_attribute;
    pub mod user_current;
}

pub mod identity {
    pub mod credential_type;
    pub mod credential;
    pub mod mfatotp;
    pub mod web_authn_credential;
    pub mod recovery_code;
}

pub mod external_identity {
    pub mod external_identity;
    pub mod identity_provider;
    pub mod identity_provider_type;
}

pub mod groups {
    pub mod group;
    pub mod group_attribute;
    pub mod group_member;
}

pub mod roles {
    pub mod role_scope;
    pub mod role;
    pub mod role_hierarchy;
    pub mod user_role;
    pub mod group_role;
    pub mod resource;
}

pub mod permissions {
    pub mod action;
    pub mod permission;
    pub mod role_permission;
    pub mod effect;
    pub mod user_permission;
}

pub mod client {
    pub mod auth_method;
    pub mod client;
    pub mod client_grant_type;
    pub mod client_redirect_uri;
    pub mod client_secret;
}

pub mod scope {
    pub mod client_scope;
    pub mod scope;
    pub mod scope_claim;
    pub mod user_consent;
    pub mod user_consent_scope;
}

pub mod token {
    pub mod authorization_code;
    pub mod access_token;
    pub mod client_jwks;
    pub mod device_code;
    pub mod device_code_status;
    pub mod jwk_key;
    pub mod jwk_use;
    pub mod refresh_token;
    pub mod token_blacklist;
}

pub mod sessions {
    pub mod session_status;
    pub mod session;
}

pub mod events {
    pub mod login_event_type;
    pub mod login_event;
    pub mod audit_event;
}

pub mod saas {
    pub mod plan;
    pub mod subscription;
    pub mod usage_counter;
    pub mod org_invitation;
    pub mod api_key;
}

pub mod prelude {
    pub use crate::status::*;
    pub use crate::versioned::*;
    pub use crate::tenancy::*;
    pub use crate::realm::*;
    pub use crate::user::*;
    pub use crate::identity::*;
    pub use crate::external_identity::*;
    pub use crate::groups::*;
    pub use crate::roles::*;
    pub use crate::permissions::*;
    pub use crate::client::*;
    pub use crate::scope::*;
    pub use crate::sessions::*;
    pub use crate::events::*;
    pub use crate::saas::*;
    pub use crate::token::*;
}

