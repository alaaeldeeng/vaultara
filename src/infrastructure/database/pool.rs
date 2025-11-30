//! Database connection pool

use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

use crate::infrastructure::config::DatabaseConfig;
use crate::infrastructure::security::JwkSet;

/// Database connection wrapper
#[derive(Clone)]
pub struct Database {
    pub pool: PgPool,
}

impl Database {
    /// Create a new database connection pool
    pub async fn new(config: &DatabaseConfig) -> anyhow::Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(Duration::from_secs(30))
            .connect(&config.url)
            .await?;

        Ok(Self { pool })
    }

    /// Run database migrations
    pub async fn run_migrations(&self) -> anyhow::Result<()> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        Ok(())
    }

    /// Health check
    pub async fn health_check(&self) -> anyhow::Result<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    /// Get active JWKS for a tenant (placeholder - would need proper implementation)
    pub async fn get_active_jwks(&self) -> anyhow::Result<JwkSet> {
        // In a real implementation, this would fetch keys from the database
        Ok(JwkSet { keys: vec![] })
    }
}
