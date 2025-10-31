pub mod status;
pub mod versioned;

pub mod tenancy {
    pub mod tenant;
    pub mod tenant_setting;
}

pub mod realm {
    pub mod realm;
}

pub mod prelude {
    pub use crate::status::*;
    pub use crate::versioned::*;
    pub use crate::tenancy::*;
    pub use crate::realm::*;
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
