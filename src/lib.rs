//! Vaultara - Enterprise Identity and Access Management Platform
//!
//! A complete authentication and authorization solution built in Rust,
//! designed as a Keycloak alternative with support for:
//! - OAuth2/OIDC
//! - Multi-tenancy
//! - RBAC + ABAC
//! - Audit logging
//! - Key rotation

pub mod api;
pub mod domain;
pub mod dto;
pub mod infrastructure;

pub use infrastructure::config::Config;
pub use infrastructure::database::Database;
