//! Vaultara SDK - Client library for integrating with Vaultara IAM
//!
//! This library provides a simple and ergonomic way to integrate your applications
//! with Vaultara Identity and Access Management platform.
//!
//! # Features
//!
//! - **Token validation**: Validate access tokens issued by Vaultara
//! - **Permission checking**: Check if users have specific permissions
//! - **Session management**: Validate and manage user sessions
//! - **User information**: Retrieve user details and attributes
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use vaultara_sdk::{VaultaraClient, VaultaraConfig};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), vaultara_sdk::Error> {
//!     // Create a client
//!     let config = VaultaraConfig::new("http://localhost:8080")
//!         .with_api_key("your-api-key");
//!     let client = VaultaraClient::new(config)?;
//!
//!     // Validate a token
//!     let validation = client.validate_token("user-token").await?;
//!     if validation.valid {
//!         println!("User: {}", validation.username.unwrap_or_default());
//!     }
//!
//!     // Check permissions
//!     let allowed = client
//!         .check_permission("tenant-id", "user-id", "orders", "create")
//!         .await?;
//!     if allowed {
//!         println!("User can create orders!");
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! # Middleware Integration
//!
//! The SDK can be used as middleware in web frameworks:
//!
//! ```rust,ignore
//! use vaultara_sdk::middleware::VaultaraAuth;
//!
//! // Axum example
//! let app = Router::new()
//!     .route("/protected", get(protected_handler))
//!     .layer(VaultaraAuth::new(client));
//! ```

pub mod client;
pub mod config;
pub mod error;
pub mod types;

#[cfg(feature = "python")]
pub mod python;

pub use client::VaultaraClient;
pub use config::VaultaraConfig;
pub use error::Error;
pub use types::*;

/// Result type alias for Vaultara SDK operations
pub type Result<T> = std::result::Result<T, Error>;
