//! Vaultara Types - Shared types for Vaultara IAM platform
//!
//! This crate provides common types used across Vaultara SDKs and the main server.

mod permission;
mod session;
mod token;
mod user;

pub use permission::*;
pub use session::*;
pub use token::*;
pub use user::*;

/// Re-export commonly used types
pub mod prelude {
    pub use crate::permission::*;
    pub use crate::session::*;
    pub use crate::token::*;
    pub use crate::user::*;
}
