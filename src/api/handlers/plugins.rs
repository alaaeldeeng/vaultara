//! Plugin management API handlers
//!
//! Provides endpoints for managing plugins including:
//! - Listing available plugins
//! - Installing/uninstalling plugins
//! - Enabling/disabling plugins per tenant
//! - Configuring plugins
//! - Plugin health checks

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::AppState;
use crate::api::extractors::Pagination;
use crate::domain::entities::{
    Plugin, PluginInstance, PluginManifest, PluginRuntime, PluginStatus, PluginType,
};
use crate::dto::response::{ApiError, ApiResponse, PaginatedResponse};

// ============================================
// REQUEST/RESPONSE TYPES
// ============================================

/// Request to install a new plugin
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct InstallPluginRequest {
    /// Plugin manifest
    pub manifest: PluginManifest,
    /// Whether to make this a global plugin (available to all tenants)
    pub is_global: Option<bool>,
}

/// Request to update plugin configuration
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct UpdatePluginConfigRequest {
    /// Configuration values (JSON)
    pub config: serde_json::Value,
}

/// Request to enable/disable a plugin for a tenant
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct SetPluginStatusRequest {
    /// Enable or disable
    pub enabled: bool,
    /// Priority (for ordering when multiple plugins of same type)
    pub priority: Option<i32>,
}

/// Plugin installation response
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallResponse {
    pub plugin: Plugin,
    pub message: String,
}

/// Plugin health check response
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct PluginHealthResponse {
    pub plugin_id: Uuid,
    pub name: String,
    pub healthy: bool,
    pub status: PluginStatus,
    pub error: Option<String>,
    pub last_invoked_at: Option<DateTime<Utc>>,
    pub invocation_count: i64,
    pub average_latency_ms: f64,
}

/// Plugin with tenant configuration
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct TenantPluginInfo {
    /// Plugin metadata
    pub plugin: Plugin,
    /// Tenant-specific configuration (if installed for tenant)
    pub instance: Option<PluginInstance>,
    /// Whether available globally
    pub is_global: bool,
}

/// Plugin configuration schema for UI
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct PluginConfigSchema {
    /// Plugin ID
    pub plugin_id: Uuid,
    /// Plugin name
    pub name: String,
    /// JSON Schema for configuration
    pub schema: serde_json::Value,
    /// Current configuration values
    pub current_config: serde_json::Value,
    /// Default configuration values
    pub default_config: serde_json::Value,
}

/// Query parameters for listing plugins
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct ListPluginsQuery {
    /// Filter by plugin type
    pub plugin_type: Option<PluginType>,
    /// Filter by status
    pub status: Option<PluginStatus>,
    /// Filter by runtime
    pub runtime: Option<PluginRuntime>,
    /// Include global plugins
    pub include_global: Option<bool>,
}

// ============================================
// GLOBAL PLUGIN MANAGEMENT (Admin)
// ============================================

/// List all installed plugins (admin)
pub async fn list_plugins(
    State(state): State<AppState>,
    Query(pagination): Query<Pagination>,
    Query(query): Query<ListPluginsQuery>,
) -> Result<Json<PaginatedResponse<Plugin>>, ApiError> {
    let plugins = state
        .db
        .list_plugins(
            query.plugin_type.clone(),
            query.status.clone(),
            query.runtime.clone(),
            pagination.limit(),
            pagination.offset(),
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let total = state
        .db
        .count_plugins(query.plugin_type, query.status, query.runtime)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: plugins,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific plugin
pub async fn get_plugin(
    State(state): State<AppState>,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<ApiResponse<Plugin>>, ApiError> {
    let plugin = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    Ok(Json(ApiResponse::success(plugin)))
}

/// Install a new plugin (admin)
pub async fn install_plugin(
    State(state): State<AppState>,
    Json(request): Json<InstallPluginRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PluginInstallResponse>>), ApiError> {
    // Validate manifest
    if request.manifest.name.is_empty() {
        return Err(ApiError::validation("Plugin name is required"));
    }

    if request.manifest.version.is_empty() {
        return Err(ApiError::validation("Plugin version is required"));
    }

    // Check if plugin with same name exists
    if let Some(_existing) = state
        .db
        .get_plugin_by_name(&request.manifest.name)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
    {
        return Err(ApiError::conflict(format!(
            "Plugin '{}' already installed",
            request.manifest.name
        )));
    }

    // Create plugin record
    let plugin = state
        .db
        .create_plugin(&request.manifest)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // If global, register it
    if request.is_global.unwrap_or(false) {
        state
            .db
            .set_plugin_global(plugin.id, true)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;
    }

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(PluginInstallResponse {
            plugin,
            message: "Plugin installed successfully".to_string(),
        })),
    ))
}

/// Uninstall a plugin (admin)
pub async fn uninstall_plugin(
    State(state): State<AppState>,
    Path(plugin_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    // Check if plugin exists
    let _ = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    // Remove all tenant instances first
    state
        .db
        .delete_plugin_instances(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Delete the plugin
    state
        .db
        .delete_plugin(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Update plugin status (admin)
pub async fn update_plugin_status(
    State(state): State<AppState>,
    Path(plugin_id): Path<Uuid>,
    Json(request): Json<SetPluginStatusRequest>,
) -> Result<Json<ApiResponse<Plugin>>, ApiError> {
    let status = if request.enabled {
        PluginStatus::Enabled
    } else {
        PluginStatus::Disabled
    };

    let plugin = state
        .db
        .update_plugin_status(plugin_id, status)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    Ok(Json(ApiResponse::success(plugin)))
}

/// Get plugin configuration schema
pub async fn get_plugin_config_schema(
    State(state): State<AppState>,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<ApiResponse<PluginConfigSchema>>, ApiError> {
    let plugin = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    let schema = PluginConfigSchema {
        plugin_id: plugin.id,
        name: plugin.name.clone(),
        schema: plugin.config_schema.clone(),
        current_config: plugin.default_config.clone(),
        default_config: plugin.default_config,
    };

    Ok(Json(ApiResponse::success(schema)))
}

/// Health check for a plugin
pub async fn plugin_health_check(
    State(state): State<AppState>,
    Path(plugin_id): Path<Uuid>,
) -> Result<Json<ApiResponse<PluginHealthResponse>>, ApiError> {
    let plugin = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    let healthy = matches!(plugin.status, PluginStatus::Enabled);

    let response = PluginHealthResponse {
        plugin_id: plugin.id,
        name: plugin.name,
        healthy,
        status: plugin.status,
        error: plugin.error_message,
        last_invoked_at: plugin.last_invoked_at,
        invocation_count: plugin.invocation_count,
        average_latency_ms: plugin.average_latency_ms,
    };

    Ok(Json(ApiResponse::success(response)))
}

// ============================================
// TENANT PLUGIN MANAGEMENT
// ============================================

/// List plugins available for a tenant
pub async fn list_tenant_plugins(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<PaginatedResponse<TenantPluginInfo>>, ApiError> {
    // Get all enabled plugins
    let plugins = state
        .db
        .list_plugins(
            None,
            Some(PluginStatus::Enabled),
            None,
            pagination.limit(),
            pagination.offset(),
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Get tenant plugin instances
    let instances = state
        .db
        .list_tenant_plugin_instances(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Get global plugins
    let global_plugins = state
        .db
        .list_global_plugins()
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let global_ids: Vec<Uuid> = global_plugins.iter().map(|p| p.id).collect();

    // Build response
    let tenant_plugins: Vec<TenantPluginInfo> = plugins
        .into_iter()
        .map(|plugin| {
            let instance = instances.iter().find(|i| i.plugin_id == plugin.id).cloned();
            let is_global = global_ids.contains(&plugin.id);
            TenantPluginInfo {
                plugin,
                instance,
                is_global,
            }
        })
        .collect();

    let total = tenant_plugins.len() as i64;

    Ok(Json(PaginatedResponse {
        data: tenant_plugins,
        total,
        page: pagination.page,
        per_page: pagination.per_page,
    }))
}

/// Get a specific plugin for a tenant
pub async fn get_tenant_plugin(
    State(state): State<AppState>,
    Path((tenant_id, plugin_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<TenantPluginInfo>>, ApiError> {
    let plugin = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    let instance = state
        .db
        .get_plugin_instance(plugin_id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let global_plugins = state
        .db
        .list_global_plugins()
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let is_global = global_plugins.iter().any(|p| p.id == plugin_id);

    Ok(Json(ApiResponse::success(TenantPluginInfo {
        plugin,
        instance,
        is_global,
    })))
}

/// Install/enable a plugin for a tenant
pub async fn install_tenant_plugin(
    State(state): State<AppState>,
    Path((tenant_id, plugin_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdatePluginConfigRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PluginInstance>>), ApiError> {
    // Check if plugin exists and is enabled
    let plugin = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    if !matches!(plugin.status, PluginStatus::Enabled) {
        return Err(ApiError::bad_request("Plugin is not enabled"));
    }

    // Check if already installed for tenant
    if let Some(_existing) = state
        .db
        .get_plugin_instance(plugin_id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
    {
        return Err(ApiError::conflict(
            "Plugin already installed for this tenant",
        ));
    }

    // Create instance
    let instance = state
        .db
        .create_plugin_instance(plugin_id, tenant_id, request.config)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(instance))))
}

/// Update plugin configuration for a tenant
pub async fn update_tenant_plugin_config(
    State(state): State<AppState>,
    Path((tenant_id, plugin_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdatePluginConfigRequest>,
) -> Result<Json<ApiResponse<PluginInstance>>, ApiError> {
    let instance = state
        .db
        .update_plugin_instance_config(plugin_id, tenant_id, request.config)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin instance not found"))?;

    Ok(Json(ApiResponse::success(instance)))
}

/// Enable/disable a plugin for a tenant
pub async fn set_tenant_plugin_status(
    State(state): State<AppState>,
    Path((tenant_id, plugin_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<SetPluginStatusRequest>,
) -> Result<Json<ApiResponse<PluginInstance>>, ApiError> {
    let instance = state
        .db
        .update_plugin_instance_status(
            plugin_id,
            tenant_id,
            request.enabled,
            request.priority.unwrap_or(0),
        )
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin instance not found"))?;

    Ok(Json(ApiResponse::success(instance)))
}

/// Uninstall a plugin for a tenant
pub async fn uninstall_tenant_plugin(
    State(state): State<AppState>,
    Path((tenant_id, plugin_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    state
        .db
        .delete_plugin_instance(plugin_id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

/// Get plugin configuration schema for tenant UI
pub async fn get_tenant_plugin_config_schema(
    State(state): State<AppState>,
    Path((tenant_id, plugin_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<PluginConfigSchema>>, ApiError> {
    let plugin = state
        .db
        .get_plugin_by_id(plugin_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Plugin not found"))?;

    let instance = state
        .db
        .get_plugin_instance(plugin_id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let current_config = instance
        .map(|i| i.config)
        .unwrap_or(plugin.default_config.clone());

    let schema = PluginConfigSchema {
        plugin_id: plugin.id,
        name: plugin.name.clone(),
        schema: plugin.config_schema.clone(),
        current_config,
        default_config: plugin.default_config,
    };

    Ok(Json(ApiResponse::success(schema)))
}
