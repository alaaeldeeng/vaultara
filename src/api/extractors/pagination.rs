//! Pagination extractor

use aide::OperationIo;
use schemars::JsonSchema;
use serde::Deserialize;

/// Pagination query parameters
#[derive(Debug, Deserialize, JsonSchema, OperationIo, Clone)]
pub struct Pagination {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_per_page")]
    pub per_page: i64,
}

fn default_page() -> i64 {
    1
}

fn default_per_page() -> i64 {
    20
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: default_page(),
            per_page: default_per_page(),
        }
    }
}

impl Pagination {
    /// Calculate the offset for database queries
    pub fn offset(&self) -> i64 {
        (self.page - 1).max(0) * self.per_page
    }

    /// Get the limit (clamped between 1 and 100)
    pub fn limit(&self) -> i64 {
        self.per_page.clamp(1, 100)
    }
}
