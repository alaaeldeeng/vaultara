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
}

pub mod identity {
    pub mod credential_type;
    pub mod credential;
    pub mod mfatotp;
    pub mod web_authn_credential;
    pub mod recovery_code;
}

pub mod groups {
    pub mod group;
    pub mod group_attribute;
    pub mod group_member;
}

pub mod prelude {
    pub use crate::status::*;
    pub use crate::versioned::*;
    pub use crate::tenancy::*;
    pub use crate::realm::*;
    pub use crate::user::*;
    pub use crate::identity::*;
    pub use crate::groups::*;
}

