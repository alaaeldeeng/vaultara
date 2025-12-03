//! Plugin runtime service
//!
//! Handles loading, installing, enabling, disabling, and invoking plugins.
//! Supports Native (libloading) and WASM (wasmtime) plugin runtimes.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::entities::{
    Plugin, PluginHookContext, PluginHookResult, PluginInstance, PluginManifest, PluginRuntime,
    PluginStatus,
};
use crate::domain::services::plugin_runtime::{LoadedPluginRuntime, RuntimeError, create_executor};

/// Plugin runtime manager
pub struct PluginManager {
    /// Loaded plugin runtimes by ID
    runtimes: Arc<RwLock<HashMap<Uuid, LoadedPluginRuntime>>>,
    /// Plugin metadata by ID
    plugins: Arc<RwLock<HashMap<Uuid, LoadedPlugin>>>,
    /// Plugin directory
    plugin_dir: PathBuf,
    /// Default plugins that apply to all tenants
    global_plugins: Arc<RwLock<Vec<Uuid>>>,
}

/// A loaded plugin instance (metadata + config)
#[derive(Clone)]
pub struct LoadedPlugin {
    /// Plugin metadata
    pub plugin: Plugin,
    /// Configuration JSON
    pub config: serde_json::Value,
    /// Runtime state
    pub state: PluginRuntimeState,
}

/// Plugin runtime state
#[derive(Clone, Debug)]
pub enum PluginRuntimeState {
    /// Not loaded
    Unloaded,
    /// Loading in progress
    Loading,
    /// Ready to execute
    Ready,
    /// Error state
    Error(String),
}

impl PluginManager {
    /// Create a new plugin manager
    pub fn new(plugin_dir: PathBuf) -> Self {
        Self {
            runtimes: Arc::new(RwLock::new(HashMap::new())),
            plugins: Arc::new(RwLock::new(HashMap::new())),
            plugin_dir,
            global_plugins: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Load a plugin from manifest
    pub async fn load_plugin(&self, manifest: &PluginManifest) -> Result<Plugin, PluginError> {
        // Validate manifest
        self.validate_manifest(manifest)?;

        // Create plugin entity
        let plugin = Plugin {
            id: Uuid::new_v4(),
            name: manifest.name.clone(),
            display_name: Some(manifest.display_name.clone()),
            description: manifest.description.clone(),
            version: manifest.version.clone(),
            author: manifest.author.clone(),
            homepage_url: manifest.homepage_url.clone(),
            plugin_type: manifest.plugin_type.clone(),
            runtime: manifest.runtime.clone(),
            config_schema: manifest
                .config_schema
                .clone()
                .unwrap_or(serde_json::json!({})),
            default_config: manifest
                .default_config
                .clone()
                .unwrap_or(serde_json::json!({})),
            entry_point: manifest.entry_point.clone(),
            required_permissions: Some(manifest.required_permissions.clone()),
            status: PluginStatus::Installing,
            error_message: None,
            invocation_count: 0,
            last_invoked_at: None,
            average_latency_ms: 0.0,
            installed_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            installed_by: None,
        };

        Ok(plugin)
    }

    /// Validate plugin manifest
    fn validate_manifest(&self, manifest: &PluginManifest) -> Result<(), PluginError> {
        if manifest.name.is_empty() {
            return Err(PluginError::InvalidManifest(
                "Plugin name is required".to_string(),
            ));
        }

        if manifest.version.is_empty() {
            return Err(PluginError::InvalidManifest(
                "Plugin version is required".to_string(),
            ));
        }

        if manifest.entry_point.is_empty() {
            return Err(PluginError::InvalidManifest(
                "Plugin entry point is required".to_string(),
            ));
        }

        // Validate entry point exists
        let entry_path = self.plugin_dir.join(&manifest.entry_point);
        if !entry_path.exists() {
            return Err(PluginError::InvalidManifest(format!(
                "Entry point not found: {}",
                manifest.entry_point
            )));
        }

        // Validate runtime-specific requirements
        match manifest.runtime {
            PluginRuntime::Native => {
                // Native plugins should be .so (Linux), .dylib (macOS), or .dll (Windows)
                let extension = entry_path.extension().and_then(|e| e.to_str());
                match extension {
                    Some("so") | Some("dylib") | Some("dll") => {}
                    _ => {
                        return Err(PluginError::InvalidManifest(
                            "Native plugins must be .so, .dylib, or .dll files".to_string(),
                        ));
                    }
                }
            }
            PluginRuntime::Wasm => {
                // WASM plugins should be .wasm files
                let extension = entry_path.extension().and_then(|e| e.to_str());
                if extension != Some("wasm") {
                    return Err(PluginError::InvalidManifest(
                        "WASM plugins must be .wasm files".to_string(),
                    ));
                }
            }
        }

        Ok(())
    }

    /// Initialize a plugin (load it into memory using the appropriate runtime)
    pub async fn initialize_plugin(
        &self,
        plugin: Plugin,
        config: serde_json::Value,
    ) -> Result<(), PluginError> {
        let plugin_id = plugin.id;
        let entry_path = self.plugin_dir.join(&plugin.entry_point);
        let config_json = serde_json::to_string(&config)
            .map_err(|e| PluginError::ConfigurationError(e.to_string()))?;

        // Create the appropriate executor based on runtime type
        let executor = create_executor(&plugin.runtime, &entry_path, &config_json)
            .map_err(|e| PluginError::LoadError(e.to_string()))?;

        // Create runtime entry
        let runtime = LoadedPluginRuntime {
            plugin_id,
            name: plugin.name.clone(),
            runtime: plugin.runtime.clone(),
            executor,
            invocation_count: 0,
            total_latency_ms: 0,
        };

        // Store the runtime
        {
            let mut runtimes = self.runtimes.write().await;
            runtimes.insert(plugin_id, runtime);
        }

        // Store plugin metadata
        {
            let loaded = LoadedPlugin {
                plugin: plugin.clone(),
                config,
                state: PluginRuntimeState::Ready,
            };
            let mut plugins = self.plugins.write().await;
            plugins.insert(plugin_id, loaded);
        }

        tracing::info!(
            plugin_id = %plugin_id,
            name = %plugin.name,
            runtime = ?plugin.runtime,
            "Plugin initialized successfully"
        );

        Ok(())
    }

    /// Execute a hook on all enabled plugins for a tenant
    pub async fn execute_hook(
        &self,
        tenant_id: Uuid,
        hook_name: &str,
        context: PluginHookContext,
        enabled_plugins: &[PluginInstance],
    ) -> Result<PluginHookResult, PluginError> {
        let mut result = PluginHookResult::default();
        let mut modified_request = context.request.clone();

        let plugins = self.plugins.read().await;

        // Sort by priority (lower number = higher priority)
        let mut sorted_instances: Vec<_> =
            enabled_plugins.iter().filter(|p| p.is_enabled).collect();
        sorted_instances.sort_by_key(|p| p.priority);

        for instance in sorted_instances {
            if let Some(loaded) = plugins.get(&instance.plugin_id) {
                if !matches!(loaded.state, PluginRuntimeState::Ready) {
                    continue;
                }

                // Merge instance config with default config
                let merged_config = merge_configs(&loaded.config, &instance.config);

                let hook_context = PluginHookContext {
                    tenant_id,
                    config: merged_config,
                    hook: hook_name.to_string(),
                    request: modified_request.clone(),
                    metadata: context.metadata.clone(),
                };

                // Execute the hook
                let (hook_result, duration) = self
                    .invoke_plugin_hook(instance.plugin_id, &hook_context)
                    .await?;

                // Update metrics
                {
                    let mut runtimes = self.runtimes.write().await;
                    if let Some(runtime) = runtimes.get_mut(&instance.plugin_id) {
                        runtime.record_invocation(duration.as_millis() as u64);
                    }
                }

                tracing::debug!(
                    plugin_id = %instance.plugin_id,
                    hook = %hook_name,
                    duration_ms = duration.as_millis() as i64,
                    "Plugin hook executed"
                );

                // Check if we should continue processing
                if !hook_result.continue_processing {
                    return Ok(hook_result);
                }

                // Update modified request if provided
                if let Some(new_request) = hook_result.modified_request {
                    modified_request = new_request;
                }

                // Merge extra data
                if let Some(extra) = hook_result.extra_data {
                    if let Some(existing) = &mut result.extra_data {
                        if let (Some(existing_obj), Some(extra_obj)) =
                            (existing.as_object_mut(), extra.as_object())
                        {
                            for (k, v) in extra_obj {
                                existing_obj.insert(k.clone(), v.clone());
                            }
                        }
                    } else {
                        result.extra_data = Some(extra);
                    }
                }
            }
        }

        result.modified_request = Some(modified_request);
        Ok(result)
    }

    /// Invoke a specific hook on a plugin
    async fn invoke_plugin_hook(
        &self,
        plugin_id: Uuid,
        context: &PluginHookContext,
    ) -> Result<(PluginHookResult, std::time::Duration), PluginError> {
        let start = std::time::Instant::now();

        // Clone the executor Arc so we can release the lock before execution
        let executor = {
            let runtimes = self.runtimes.read().await;
            let runtime = runtimes
                .get(&plugin_id)
                .ok_or(PluginError::NotFound(plugin_id))?;
            runtime.executor.clone()
        };

        // Execute the hook using the runtime executor (lock released)
        let result = executor
            .execute_hook(&context.hook, context)
            .map_err(|e| PluginError::InvocationError(e.to_string()))?;

        let duration = start.elapsed();
        Ok((result, duration))
    }

    /// Unload a plugin from memory
    pub async fn unload_plugin(&self, plugin_id: Uuid) -> Result<(), PluginError> {
        // Remove from runtimes
        {
            let mut runtimes = self.runtimes.write().await;
            runtimes.remove(&plugin_id);
        }

        // Remove from plugins
        {
            let mut plugins = self.plugins.write().await;
            plugins.remove(&plugin_id);
        }

        tracing::info!(plugin_id = %plugin_id, "Plugin unloaded");
        Ok(())
    }

    /// Check if a plugin is loaded
    pub async fn is_loaded(&self, plugin_id: Uuid) -> bool {
        let runtimes = self.runtimes.read().await;
        runtimes.contains_key(&plugin_id)
    }

    /// Get plugin status
    pub async fn get_plugin_state(&self, plugin_id: Uuid) -> Option<PluginRuntimeState> {
        let plugins = self.plugins.read().await;
        plugins.get(&plugin_id).map(|p| p.state.clone())
    }

    /// Register a global plugin (available to all tenants)
    pub async fn register_global_plugin(&self, plugin_id: Uuid) {
        let mut global = self.global_plugins.write().await;
        if !global.contains(&plugin_id) {
            global.push(plugin_id);
        }
    }

    /// Unregister a global plugin
    pub async fn unregister_global_plugin(&self, plugin_id: Uuid) {
        let mut global = self.global_plugins.write().await;
        global.retain(|id| *id != plugin_id);
    }

    /// Get global plugin IDs
    pub async fn get_global_plugins(&self) -> Vec<Uuid> {
        let global = self.global_plugins.read().await;
        global.clone()
    }

    /// Perform health check on a plugin
    pub async fn health_check(&self, plugin_id: Uuid) -> Result<bool, PluginError> {
        let runtimes = self.runtimes.read().await;

        match runtimes.get(&plugin_id) {
            Some(runtime) => runtime
                .executor
                .health_check()
                .map_err(|e| PluginError::HealthCheckFailed(e.to_string())),
            None => Err(PluginError::NotFound(plugin_id)),
        }
    }

    /// Get plugin metrics
    pub async fn get_plugin_metrics(&self, plugin_id: Uuid) -> Option<PluginMetrics> {
        let runtimes = self.runtimes.read().await;
        runtimes.get(&plugin_id).map(|r| PluginMetrics {
            invocation_count: r.invocation_count,
            average_latency_ms: r.average_latency_ms(),
        })
    }
}

/// Plugin metrics
#[derive(Debug, Clone)]
pub struct PluginMetrics {
    pub invocation_count: u64,
    pub average_latency_ms: f64,
}

/// Merge two JSON configs (instance overrides default)
fn merge_configs(default: &serde_json::Value, instance: &serde_json::Value) -> serde_json::Value {
    if let (Some(default_obj), Some(instance_obj)) = (default.as_object(), instance.as_object()) {
        let mut merged = default_obj.clone();
        for (k, v) in instance_obj {
            merged.insert(k.clone(), v.clone());
        }
        serde_json::Value::Object(merged)
    } else {
        instance.clone()
    }
}

/// Plugin error types
#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("Invalid manifest: {0}")]
    InvalidManifest(String),

    #[error("Failed to load plugin: {0}")]
    LoadError(String),

    #[error("Plugin invocation error: {0}")]
    InvocationError(String),

    #[error("Plugin not found: {0}")]
    NotFound(Uuid),

    #[error("Plugin health check failed: {0}")]
    HealthCheckFailed(String),

    #[error("Plugin configuration error: {0}")]
    ConfigurationError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Runtime error: {0}")]
    RuntimeError(#[from] RuntimeError),
}
