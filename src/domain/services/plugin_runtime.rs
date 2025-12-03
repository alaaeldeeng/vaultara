//! Plugin runtime implementations for Native (libloading) and WASM (wasmtime)

use libloading::{Library, Symbol};
use std::path::Path;
use std::sync::Arc;
use wasmtime::{Engine, Instance, Linker, Module, Store};

use crate::domain::entities::{PluginHookContext, PluginHookResult, PluginRuntime};

/// Plugin runtime trait for executing hooks
pub trait PluginExecutor: Send + Sync {
    /// Execute a hook
    fn execute_hook(
        &self,
        hook: &str,
        context: &PluginHookContext,
    ) -> Result<PluginHookResult, RuntimeError>;

    /// Health check
    fn health_check(&self) -> Result<bool, RuntimeError>;

    /// Shutdown the executor (no-op for most executors as cleanup happens on drop)
    fn shutdown(&self) -> Result<(), RuntimeError>;
}

/// Native plugin executor using libloading
pub struct NativePluginExecutor {
    /// Loaded library
    #[allow(dead_code)]
    library: Library,
    /// Plugin info
    pub plugin_info: NativePluginInfo,
}

/// Information about a native plugin
#[derive(Debug, Clone)]
pub struct NativePluginInfo {
    pub name: String,
    pub version: String,
    pub display_name: String,
}

/// Function pointer types for native plugins
type PluginInfoFn = unsafe extern "C" fn() -> *const std::ffi::c_char;
type PluginVersionFn = unsafe extern "C" fn() -> *const std::ffi::c_char;
type PluginDisplayNameFn = unsafe extern "C" fn() -> *const std::ffi::c_char;
type PluginInitFn = unsafe extern "C" fn(*const std::ffi::c_char) -> i32;
type PluginShutdownFn = unsafe extern "C" fn() -> i32;
type PluginHealthCheckFn = unsafe extern "C" fn() -> i32;
type PluginExecuteHookFn = unsafe extern "C" fn(
    *const std::ffi::c_char,
    *const std::ffi::c_char,
) -> *const std::ffi::c_char;
type PluginFreeStringFn = unsafe extern "C" fn(*const std::ffi::c_char);

impl NativePluginExecutor {
    /// Load a native plugin from a shared library path
    pub fn load(path: &Path, config_json: &str) -> Result<Self, RuntimeError> {
        // Validate path exists
        if !path.exists() {
            return Err(RuntimeError::LoadError(format!(
                "Plugin file not found: {:?}",
                path
            )));
        }

        // Load the library
        let library = unsafe {
            Library::new(path)
                .map_err(|e| RuntimeError::LoadError(format!("Failed to load library: {}", e)))?
        };

        // Get plugin info
        let plugin_info = unsafe {
            // Get name
            let info_fn: Symbol<PluginInfoFn> =
                library.get(b"vaultara_plugin_name\0").map_err(|e| {
                    RuntimeError::LoadError(format!("Missing vaultara_plugin_name symbol: {}", e))
                })?;
            let name_ptr = info_fn();
            let name = if name_ptr.is_null() {
                "unknown".to_string()
            } else {
                std::ffi::CStr::from_ptr(name_ptr)
                    .to_string_lossy()
                    .into_owned()
            };

            // Get version
            let version_fn: Symbol<PluginVersionFn> =
                library.get(b"vaultara_plugin_version\0").map_err(|e| {
                    RuntimeError::LoadError(format!(
                        "Missing vaultara_plugin_version symbol: {}",
                        e
                    ))
                })?;
            let version_ptr = version_fn();
            let version = if version_ptr.is_null() {
                "0.0.0".to_string()
            } else {
                std::ffi::CStr::from_ptr(version_ptr)
                    .to_string_lossy()
                    .into_owned()
            };

            // Get display name (optional)
            let display_name = if let Ok(display_fn) =
                library.get::<PluginDisplayNameFn>(b"vaultara_plugin_display_name\0")
            {
                let display_ptr = display_fn();
                if display_ptr.is_null() {
                    name.clone()
                } else {
                    std::ffi::CStr::from_ptr(display_ptr)
                        .to_string_lossy()
                        .into_owned()
                }
            } else {
                name.clone()
            };

            NativePluginInfo {
                name,
                version,
                display_name,
            }
        };

        // Initialize the plugin
        unsafe {
            if let Ok(init_fn) = library.get::<PluginInitFn>(b"vaultara_plugin_init\0") {
                let config_cstr = std::ffi::CString::new(config_json).map_err(|e| {
                    RuntimeError::ConfigError(format!("Invalid config string: {}", e))
                })?;
                let result = init_fn(config_cstr.as_ptr());
                if result != 0 {
                    return Err(RuntimeError::InitError(format!(
                        "Plugin initialization failed with code: {}",
                        result
                    )));
                }
            }
        }

        Ok(Self {
            library,
            plugin_info,
        })
    }
}

impl PluginExecutor for NativePluginExecutor {
    fn execute_hook(
        &self,
        hook: &str,
        context: &PluginHookContext,
    ) -> Result<PluginHookResult, RuntimeError> {
        let context_json = serde_json::to_string(context)
            .map_err(|e| RuntimeError::SerializationError(e.to_string()))?;

        unsafe {
            // Get the execute_hook function
            let execute_fn: Symbol<PluginExecuteHookFn> = self
                .library
                .get(b"vaultara_plugin_execute_hook\0")
                .map_err(|e| {
                    RuntimeError::InvocationError(format!("Missing execute_hook symbol: {}", e))
                })?;

            let hook_cstr = std::ffi::CString::new(hook).map_err(|e| {
                RuntimeError::InvocationError(format!("Invalid hook string: {}", e))
            })?;
            let context_cstr = std::ffi::CString::new(context_json).map_err(|e| {
                RuntimeError::InvocationError(format!("Invalid context string: {}", e))
            })?;

            let result_ptr = execute_fn(hook_cstr.as_ptr(), context_cstr.as_ptr());

            if result_ptr.is_null() {
                return Ok(PluginHookResult::default());
            }

            let result_str = std::ffi::CStr::from_ptr(result_ptr).to_string_lossy();
            let result: PluginHookResult = serde_json::from_str(&result_str).map_err(|e| {
                RuntimeError::SerializationError(format!("Invalid result JSON: {}", e))
            })?;

            // Free the result string if the plugin provides a free function
            if let Ok(free_fn) = self
                .library
                .get::<PluginFreeStringFn>(b"vaultara_plugin_free_string\0")
            {
                free_fn(result_ptr);
            }

            Ok(result)
        }
    }

    fn health_check(&self) -> Result<bool, RuntimeError> {
        unsafe {
            if let Ok(health_fn) = self
                .library
                .get::<PluginHealthCheckFn>(b"vaultara_plugin_health_check\0")
            {
                let result = health_fn();
                Ok(result == 0)
            } else {
                // If no health check function, assume healthy
                Ok(true)
            }
        }
    }

    fn shutdown(&self) -> Result<(), RuntimeError> {
        unsafe {
            if let Ok(shutdown_fn) = self
                .library
                .get::<PluginShutdownFn>(b"vaultara_plugin_shutdown\0")
            {
                let result = shutdown_fn();
                if result != 0 {
                    return Err(RuntimeError::ShutdownError(format!(
                        "Plugin shutdown failed with code: {}",
                        result
                    )));
                }
            }
        }
        Ok(())
    }
}

/// WASM plugin executor using wasmtime
pub struct WasmPluginExecutor {
    /// Wasmtime engine
    engine: Engine,
    /// Compiled module
    module: Module,
    /// Plugin info
    pub plugin_info: WasmPluginInfo,
    /// Plugin config
    config: String,
}

/// Information about a WASM plugin
#[derive(Debug, Clone)]
pub struct WasmPluginInfo {
    pub name: String,
    pub version: String,
}

/// WASM store state
struct WasmState {
    /// Input buffer for passing data to WASM
    input_buffer: Vec<u8>,
    /// Output buffer for receiving data from WASM
    output_buffer: Vec<u8>,
}

impl WasmPluginExecutor {
    /// Load a WASM plugin from a file
    pub fn load(path: &Path, config_json: &str) -> Result<Self, RuntimeError> {
        // Validate path exists
        if !path.exists() {
            return Err(RuntimeError::LoadError(format!(
                "WASM file not found: {:?}",
                path
            )));
        }

        // Create engine
        let engine = Engine::default();

        // Load and compile the module
        let module = Module::from_file(&engine, path)
            .map_err(|e| RuntimeError::LoadError(format!("Failed to load WASM module: {}", e)))?;

        // Get plugin info by instantiating and calling info functions
        let plugin_info = Self::get_plugin_info(&engine, &module)?;

        Ok(Self {
            engine,
            module,
            plugin_info,
            config: config_json.to_string(),
        })
    }

    fn get_plugin_info(engine: &Engine, module: &Module) -> Result<WasmPluginInfo, RuntimeError> {
        let mut store = Store::new(
            engine,
            WasmState {
                input_buffer: Vec::new(),
                output_buffer: Vec::new(),
            },
        );

        let linker = Self::create_linker(engine)?;

        let instance = linker.instantiate(&mut store, module).map_err(|e| {
            RuntimeError::LoadError(format!("Failed to instantiate WASM module: {}", e))
        })?;

        // Get name
        let name = Self::call_string_fn(&mut store, &instance, "vaultara_plugin_name")
            .unwrap_or_else(|_| "unknown".to_string());

        // Get version
        let version = Self::call_string_fn(&mut store, &instance, "vaultara_plugin_version")
            .unwrap_or_else(|_| "0.0.0".to_string());

        Ok(WasmPluginInfo { name, version })
    }

    fn create_linker(engine: &Engine) -> Result<Linker<WasmState>, RuntimeError> {
        let mut linker = Linker::new(engine);

        // Add host functions for string passing
        linker
            .func_wrap(
                "env",
                "vaultara_host_get_input_len",
                |caller: wasmtime::Caller<'_, WasmState>| -> i32 {
                    caller.data().input_buffer.len() as i32
                },
            )
            .map_err(|e| RuntimeError::LoadError(format!("Failed to add host function: {}", e)))?;

        linker
            .func_wrap(
                "env",
                "vaultara_host_get_input",
                |mut caller: wasmtime::Caller<'_, WasmState>, ptr: i32| {
                    let input = caller.data().input_buffer.clone();
                    if let Some(memory) = caller.get_export("memory").and_then(|e| e.into_memory())
                    {
                        let _ = memory.write(&mut caller, ptr as usize, &input);
                    }
                },
            )
            .map_err(|e| RuntimeError::LoadError(format!("Failed to add host function: {}", e)))?;

        linker
            .func_wrap(
                "env",
                "vaultara_host_set_output",
                |mut caller: wasmtime::Caller<'_, WasmState>, ptr: i32, len: i32| {
                    if let Some(memory) = caller.get_export("memory").and_then(|e| e.into_memory())
                    {
                        let mut buffer = vec![0u8; len as usize];
                        if memory.read(&caller, ptr as usize, &mut buffer).is_ok() {
                            caller.data_mut().output_buffer = buffer;
                        }
                    }
                },
            )
            .map_err(|e| RuntimeError::LoadError(format!("Failed to add host function: {}", e)))?;

        Ok(linker)
    }

    fn call_string_fn(
        store: &mut Store<WasmState>,
        instance: &Instance,
        fn_name: &str,
    ) -> Result<String, RuntimeError> {
        let func = instance
            .get_typed_func::<(), i32>(&mut *store, fn_name)
            .map_err(|e| {
                RuntimeError::InvocationError(format!("Function {} not found: {}", fn_name, e))
            })?;

        let len = func.call(&mut *store, ()).map_err(|e| {
            RuntimeError::InvocationError(format!("Failed to call {}: {}", fn_name, e))
        })?;

        if len <= 0 {
            return Ok(String::new());
        }

        let output = store.data().output_buffer.clone();
        String::from_utf8(output)
            .map_err(|e| RuntimeError::SerializationError(format!("Invalid UTF-8: {}", e)))
    }
}

impl PluginExecutor for WasmPluginExecutor {
    fn execute_hook(
        &self,
        hook: &str,
        context: &PluginHookContext,
    ) -> Result<PluginHookResult, RuntimeError> {
        // Create input with hook name and context
        let input = serde_json::json!({
            "hook": hook,
            "context": context,
            "config": serde_json::from_str::<serde_json::Value>(&self.config).unwrap_or_default()
        });

        let input_bytes = serde_json::to_vec(&input)
            .map_err(|e| RuntimeError::SerializationError(e.to_string()))?;

        let mut store = Store::new(
            &self.engine,
            WasmState {
                input_buffer: input_bytes,
                output_buffer: Vec::new(),
            },
        );

        let linker = Self::create_linker(&self.engine)?;

        let instance = linker
            .instantiate(&mut store, &self.module)
            .map_err(|e| RuntimeError::InvocationError(format!("Failed to instantiate: {}", e)))?;

        // Call the execute_hook function
        let func = instance
            .get_typed_func::<(), i32>(&mut store, "vaultara_plugin_execute_hook")
            .map_err(|e| RuntimeError::InvocationError(format!("execute_hook not found: {}", e)))?;

        let result_len = func
            .call(&mut store, ())
            .map_err(|e| RuntimeError::InvocationError(format!("Hook execution failed: {}", e)))?;

        if result_len <= 0 {
            return Ok(PluginHookResult::default());
        }

        let output = store.data().output_buffer.clone();
        let result: PluginHookResult = serde_json::from_slice(&output)
            .map_err(|e| RuntimeError::SerializationError(format!("Invalid result JSON: {}", e)))?;

        Ok(result)
    }

    fn health_check(&self) -> Result<bool, RuntimeError> {
        let mut store = Store::new(
            &self.engine,
            WasmState {
                input_buffer: Vec::new(),
                output_buffer: Vec::new(),
            },
        );

        let linker = Self::create_linker(&self.engine)?;

        let instance = linker
            .instantiate(&mut store, &self.module)
            .map_err(|e| RuntimeError::InvocationError(format!("Failed to instantiate: {}", e)))?;

        // Try to call health_check if it exists
        if let Ok(func) =
            instance.get_typed_func::<(), i32>(&mut store, "vaultara_plugin_health_check")
        {
            match func.call(&mut store, ()) {
                Ok(result) => Ok(result == 0),
                Err(e) => {
                    tracing::warn!(error = %e, "WASM plugin health check failed");
                    Ok(false)
                }
            }
        } else {
            Ok(true)
        }
    }

    fn shutdown(&self) -> Result<(), RuntimeError> {
        // WASM modules are automatically cleaned up
        Ok(())
    }
}

/// Runtime error types
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("Failed to load plugin: {0}")]
    LoadError(String),

    #[error("Plugin initialization failed: {0}")]
    InitError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Hook invocation error: {0}")]
    InvocationError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Plugin shutdown error: {0}")]
    ShutdownError(String),
}

/// Create a plugin executor based on runtime type
pub fn create_executor(
    runtime: &PluginRuntime,
    path: &Path,
    config_json: &str,
) -> Result<Arc<dyn PluginExecutor>, RuntimeError> {
    match runtime {
        PluginRuntime::Native => {
            let executor = NativePluginExecutor::load(path, config_json)?;
            Ok(Arc::new(executor))
        }
        PluginRuntime::Wasm => {
            let executor = WasmPluginExecutor::load(path, config_json)?;
            Ok(Arc::new(executor))
        }
    }
}

/// Loaded plugin with its executor
pub struct LoadedPluginRuntime {
    /// Plugin ID
    pub plugin_id: uuid::Uuid,
    /// Plugin name
    pub name: String,
    /// Runtime type
    pub runtime: PluginRuntime,
    /// Executor instance
    pub executor: Arc<dyn PluginExecutor>,
    /// Metrics
    pub invocation_count: u64,
    pub total_latency_ms: u64,
}

impl LoadedPluginRuntime {
    /// Record an invocation
    pub fn record_invocation(&mut self, latency_ms: u64) {
        self.invocation_count += 1;
        self.total_latency_ms += latency_ms;
    }

    /// Get average latency
    pub fn average_latency_ms(&self) -> f64 {
        if self.invocation_count == 0 {
            0.0
        } else {
            self.total_latency_ms as f64 / self.invocation_count as f64
        }
    }
}
