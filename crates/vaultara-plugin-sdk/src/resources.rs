//! Custom resource provider traits

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{PluginConfig, PluginContext, PluginResult};

/// Resource definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceDefinition {
    /// Resource type name (e.g., "sms_provider", "custom_field")
    pub resource_type: String,
    /// Display name
    pub display_name: String,
    /// Description
    pub description: String,
    /// Schema for resource data
    pub schema: serde_json::Value,
    /// Supported operations
    pub operations: Vec<ResourceOperation>,
    /// Icon URL
    pub icon: Option<String>,
}

/// Resource operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceOperation {
    Create,
    Read,
    Update,
    Delete,
    List,
    Search,
}

/// Resource instance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    /// Resource ID
    pub id: Uuid,
    /// Resource type
    pub resource_type: String,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Resource name
    pub name: String,
    /// Resource data
    pub data: serde_json::Value,
    /// Created at
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Updated at
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// Created by user ID
    pub created_by: Option<Uuid>,
    /// Metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Resource query
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceQuery {
    /// Filter by tenant
    pub tenant_id: Option<Uuid>,
    /// Filter by name (partial match)
    pub name_contains: Option<String>,
    /// Filter by data fields
    pub filters: HashMap<String, serde_json::Value>,
    /// Page number
    pub page: Option<u32>,
    /// Page size
    pub page_size: Option<u32>,
    /// Sort field
    pub sort_by: Option<String>,
    /// Sort descending
    pub sort_desc: bool,
}

/// Resource query result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceQueryResult {
    /// Resources
    pub resources: Vec<Resource>,
    /// Total count
    pub total: u64,
    /// Page number
    pub page: u32,
    /// Page size
    pub page_size: u32,
}

/// Resource provider trait
pub trait ResourceProvider: Send + Sync {
    /// Provider name
    fn name(&self) -> &str;

    /// Get resource definitions
    fn definitions(&self) -> Vec<ResourceDefinition>;

    /// Initialize the provider
    fn initialize(&mut self, config: PluginConfig) -> PluginResult<()>;

    /// Create a resource
    async fn create(
        &self,
        resource_type: &str,
        name: &str,
        data: serde_json::Value,
        context: &PluginContext,
    ) -> PluginResult<Resource>;

    /// Get a resource by ID
    async fn get(&self, resource_type: &str, id: Uuid) -> PluginResult<Option<Resource>>;

    /// Update a resource
    async fn update(
        &self,
        resource_type: &str,
        id: Uuid,
        data: serde_json::Value,
        context: &PluginContext,
    ) -> PluginResult<Resource>;

    /// Delete a resource
    async fn delete(&self, resource_type: &str, id: Uuid) -> PluginResult<()>;

    /// List/search resources
    async fn list(
        &self,
        resource_type: &str,
        query: ResourceQuery,
    ) -> PluginResult<ResourceQueryResult>;

    /// Validate resource data
    fn validate(
        &self,
        _resource_type: &str,
        _data: &serde_json::Value,
    ) -> PluginResult<Vec<ValidationError>> {
        Ok(vec![])
    }
}

/// Validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Field path (e.g., "data.phone")
    pub field: String,
    /// Error message
    pub message: String,
    /// Error code
    pub code: String,
}
