#![allow(async_fn_in_trait)]

//! Vaultara Plugin SDK
//!
//! This SDK allows you to create custom plugins for Vaultara IAM platform.
//!
//! # Plugin Types
//!
//! - **Authentication Providers** - Custom authentication methods (SMS, hardware tokens, etc.)
//! - **Notification Providers** - Custom notification channels (SMS, Slack, Teams, etc.)
//! - **Resource Providers** - Custom resource definitions and handlers
//! - **Hook Handlers** - Pre/post authentication, authorization, and user lifecycle hooks
//!
//! # Example
//!
//! ```rust,ignore
//! use vaultara_plugin_sdk::prelude::*;
//!
//! struct MyPlugin {
//!     config: Option<PluginConfig>,
//! }
//!
//! impl Default for MyPlugin {
//!     fn default() -> Self {
//!         Self { config: None }
//!     }
//! }
//!
//! impl VaultaraPlugin for MyPlugin {
//!     const NAME: &'static str = "my-plugin";
//!     const VERSION: &'static str = "1.0.0";
//!     const DISPLAY_NAME: &'static str = "My Custom Plugin";
//!
//!     fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
//!         self.config = Some(config);
//!         Ok(())
//!     }
//!
//!     fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
//!         HookResult::continue_flow()
//!     }
//! }
//!
//! // Register the plugin
//! vaultara_plugin!(MyPlugin);
//! ```

pub mod auth;
pub mod error;
pub mod ffi;
pub mod hooks;
pub mod notification;
pub mod resources;
pub mod types;

pub use auth::*;
pub use error::*;
pub use hooks::*;
pub use notification::*;
pub use resources::*;
pub use types::*;

// Re-export FFI types with explicit names to avoid conflicts
pub use ffi::{HookContext, HookResult, VaultaraPlugin, hooks as ffi_hooks};
// Re-export PluginConfig from ffi (the more complete version)
pub use ffi::PluginConfig;

pub use serde_json;
pub use vaultara_types;

/// Prelude module for common imports
pub mod prelude {
    pub use crate::auth::*;
    pub use crate::error::*;
    pub use crate::hooks::*;
    pub use crate::notification::*;
    pub use crate::resources::*;
    // Import types (without duplicate PluginConfig - use FFI version)
    pub use crate::types::{
        ConfigField, ConfigFieldType, HookType, PluginContext, PluginInfo, PluginType,
    };
    // Import from FFI (canonical VaultaraPlugin trait and related types)
    pub use crate::ffi::{HookContext, HookResult, PluginConfig, VaultaraPlugin, hooks};
    pub use vaultara_types::*;
}

/// Plugin registration macro for native plugins (libloading)
///
/// This macro generates all the necessary FFI exports for the Vaultara plugin runtime:
/// - `vaultara_plugin_name()` - Returns the plugin name
/// - `vaultara_plugin_version()` - Returns the plugin version
/// - `vaultara_plugin_display_name()` - Returns the display name
/// - `vaultara_plugin_init()` - Initializes the plugin with configuration
/// - `vaultara_plugin_execute_hook()` - Executes a hook
/// - `vaultara_plugin_shutdown()` - Shuts down the plugin
/// - `vaultara_plugin_health_check()` - Health check
/// - `vaultara_plugin_free_string()` - Frees strings allocated by the plugin
///
/// # Example
///
/// ```rust,ignore
/// use vaultara_plugin_sdk::prelude::*;
///
/// struct MyPlugin {
///     initialized: bool,
/// }
///
/// impl Default for MyPlugin {
///     fn default() -> Self {
///         Self { initialized: false }
///     }
/// }
///
/// impl VaultaraPlugin for MyPlugin {
///     const NAME: &'static str = "my-plugin";
///     const VERSION: &'static str = "1.0.0";
///     const DISPLAY_NAME: &'static str = "My Plugin";
///
///     fn init(&mut self, _config: PluginConfig) -> Result<(), PluginError> {
///         self.initialized = true;
///         Ok(())
///     }
///
///     fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
///         HookResult::continue_flow()
///     }
/// }
///
/// vaultara_plugin!(MyPlugin);
/// ```
#[macro_export]
macro_rules! vaultara_plugin {
    ($plugin_type:ty) => {
        // Thread-local storage for the plugin instance.
        //
        // Design rationale: Thread-local storage is used intentionally for FFI safety.
        // Each thread that loads the plugin gets its own instance, preventing data races
        // across FFI boundaries. The plugin runtime (libloading) typically uses plugins
        // from a single thread, and this pattern ensures safe state isolation.
        // For multi-threaded scenarios, the host runtime handles synchronization.
        std::thread_local! {
            static PLUGIN_INSTANCE: std::cell::RefCell<Option<$plugin_type>> = std::cell::RefCell::new(None);
        }

        /// Returns the plugin name as a C string
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_name() -> *const std::ffi::c_char {
            static NAME: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
            NAME.get_or_init(|| {
                std::ffi::CString::new(<$plugin_type as $crate::VaultaraPlugin>::NAME)
                    .unwrap_or_else(|_| std::ffi::CString::new("unknown").unwrap())
            }).as_ptr()
        }

        /// Returns the plugin version as a C string
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_version() -> *const std::ffi::c_char {
            static VERSION: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
            VERSION.get_or_init(|| {
                std::ffi::CString::new(<$plugin_type as $crate::VaultaraPlugin>::VERSION)
                    .unwrap_or_else(|_| std::ffi::CString::new("0.0.0").unwrap())
            }).as_ptr()
        }

        /// Returns the plugin display name as a C string
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_display_name() -> *const std::ffi::c_char {
            static DISPLAY_NAME: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
            DISPLAY_NAME.get_or_init(|| {
                std::ffi::CString::new(<$plugin_type as $crate::VaultaraPlugin>::DISPLAY_NAME)
                    .unwrap_or_else(|_| std::ffi::CString::new("Unknown Plugin").unwrap())
            }).as_ptr()
        }

        /// Initializes the plugin with configuration JSON
        /// Returns 0 on success, non-zero on failure
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_init(config_ptr: *const std::ffi::c_char) -> i32 {
            let config_str = if config_ptr.is_null() {
                "{}"
            } else {
                match unsafe { std::ffi::CStr::from_ptr(config_ptr) }.to_str() {
                    Ok(s) => s,
                    Err(_) => return -1,
                }
            };

            let config: $crate::PluginConfig = match $crate::serde_json::from_str(config_str) {
                Ok(c) => c,
                Err(_) => $crate::PluginConfig::default(),
            };

            PLUGIN_INSTANCE.with(|instance| {
                let mut plugin = <$plugin_type>::default();
                match plugin.init(config) {
                    Ok(()) => {
                        *instance.borrow_mut() = Some(plugin);
                        0
                    }
                    Err(_) => -2,
                }
            })
        }

        /// Executes a hook with the given context
        /// Returns a JSON string with the result (must be freed with vaultara_plugin_free_string)
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_execute_hook(
            hook_ptr: *const std::ffi::c_char,
            context_ptr: *const std::ffi::c_char,
        ) -> *const std::ffi::c_char {
            let hook = if hook_ptr.is_null() {
                return std::ptr::null();
            } else {
                match unsafe { std::ffi::CStr::from_ptr(hook_ptr) }.to_str() {
                    Ok(s) => s,
                    Err(_) => return std::ptr::null(),
                }
            };

            let context_str = if context_ptr.is_null() {
                "{}"
            } else {
                match unsafe { std::ffi::CStr::from_ptr(context_ptr) }.to_str() {
                    Ok(s) => s,
                    Err(_) => return std::ptr::null(),
                }
            };

            let context: $crate::HookContext = match $crate::serde_json::from_str(context_str) {
                Ok(c) => c,
                Err(_) => return std::ptr::null(),
            };

            let result = PLUGIN_INSTANCE.with(|instance| {
                let instance = instance.borrow();
                match instance.as_ref() {
                    Some(plugin) => plugin.execute_hook(hook, &context),
                    None => $crate::HookResult::error("Plugin not initialized"),
                }
            });

            match $crate::serde_json::to_string(&result) {
                Ok(json) => {
                    match std::ffi::CString::new(json) {
                        Ok(cstr) => cstr.into_raw(),
                        Err(_) => std::ptr::null(),
                    }
                }
                Err(_) => std::ptr::null(),
            }
        }

        /// Shuts down the plugin
        /// Returns 0 on success, non-zero on failure
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_shutdown() -> i32 {
            PLUGIN_INSTANCE.with(|instance| {
                let mut instance = instance.borrow_mut();
                if let Some(ref mut plugin) = *instance {
                    match plugin.shutdown() {
                        Ok(()) => {
                            *instance = None;
                            0
                        }
                        Err(_) => -1,
                    }
                } else {
                    0
                }
            })
        }

        /// Health check
        /// Returns 0 if healthy, non-zero otherwise
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_health_check() -> i32 {
            PLUGIN_INSTANCE.with(|instance| {
                let instance = instance.borrow();
                match instance.as_ref() {
                    Some(plugin) => {
                        if plugin.health_check() { 0 } else { 1 }
                    }
                    None => -1, // Not initialized
                }
            })
        }

        /// Frees a string allocated by the plugin
        ///
        /// # Safety
        /// The pointer must have been obtained from `vaultara_plugin_execute_hook`
        /// and must not be used after this call. The `*const` signature is intentional
        /// to indicate read-only access semantics, but ownership is transferred.
        #[unsafe(no_mangle)]
        pub extern "C" fn vaultara_plugin_free_string(ptr: *const std::ffi::c_char) {
            if !ptr.is_null() {
                // SAFETY: The pointer was created by CString::into_raw() in execute_hook
                // We cast to *mut because CString::from_raw requires mutable ownership
                unsafe {
                    let _ = std::ffi::CString::from_raw(ptr as *mut std::ffi::c_char);
                }
            }
        }
    };
}
