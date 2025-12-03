# Vaultara Plugin SDK

SDK for creating plugins that extend Vaultara IAM platform functionality.

## Overview

The Vaultara Plugin SDK allows you to create custom plugins that integrate seamlessly with Vaultara's authentication, notification, and authorization systems. Plugins are loaded as native dynamic libraries (libloading) or WebAssembly modules (wasmtime).

## Supported Runtimes

| Runtime | Extension | Description |
|---------|-----------|-------------|
| **Native** | `.so`, `.dylib`, `.dll` | Native shared libraries loaded via libloading |
| **WASM** | `.wasm` | WebAssembly modules executed via wasmtime |

## Installation

Add to your `Cargo.toml`:

```toml
[package]
name = "my-vaultara-plugin"
version = "1.0.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]  # Required for native plugins

[dependencies]
vaultara-plugin-sdk = "0.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.0", features = ["v4", "serde"] }
```

## Quick Start

### Creating a Native Plugin

```rust
use serde::{Deserialize, Serialize};
use vaultara_plugin_sdk::prelude::*;
use vaultara_plugin_sdk::vaultara_plugin;

// Define your configuration as a typed struct
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MyConfig {
    pub api_key: Option<String>,
    pub enabled: bool,
}

// Define your plugin struct
pub struct MyPlugin {
    config: Option<MyConfig>,
    initialized: bool,
}

impl Default for MyPlugin {
    fn default() -> Self {
        Self {
            config: None,
            initialized: false,
        }
    }
}

// Implement the VaultaraPlugin trait
impl VaultaraPlugin for MyPlugin {
    const NAME: &'static str = "my-plugin";
    const VERSION: &'static str = "1.0.0";
    const DISPLAY_NAME: &'static str = "My Custom Plugin";

    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError> {
        // Parse configuration into typed struct
        self.config = Some(config.into_typed::<MyConfig>()?);
        self.initialized = true;
        Ok(())
    }

    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult {
        match hook {
            hooks::PRE_AUTH => {
                // Custom pre-authentication logic
                if let Some(ip) = &context.ip_address {
                    if ip.starts_with("10.") {
                        return HookResult::continue_flow();
                    }
                }
                HookResult::stop("Access denied from external network")
            }
            _ => HookResult::continue_flow(),
        }
    }

    fn shutdown(&mut self) -> Result<(), PluginError> {
        self.initialized = false;
        Ok(())
    }

    fn health_check(&self) -> bool {
        self.initialized
    }
}

// Register the plugin - generates all FFI exports
vaultara_plugin!(MyPlugin);
```

## The `vaultara_plugin!` Macro

The `vaultara_plugin!` macro generates all necessary FFI exports for the Vaultara runtime:

| Export | Description |
|--------|-------------|
| `vaultara_plugin_name()` | Returns plugin name as C string |
| `vaultara_plugin_version()` | Returns plugin version as C string |
| `vaultara_plugin_display_name()` | Returns display name as C string |
| `vaultara_plugin_init(config)` | Initializes plugin with JSON config |
| `vaultara_plugin_execute_hook(hook, context)` | Executes a hook |
| `vaultara_plugin_shutdown()` | Cleans up plugin resources |
| `vaultara_plugin_health_check()` | Returns health status |
| `vaultara_plugin_free_string(ptr)` | Frees allocated strings |

## Core Types

### `VaultaraPlugin` Trait

The main trait that all plugins must implement:

```rust
pub trait VaultaraPlugin: Default + Send + Sync {
    const NAME: &'static str;
    const VERSION: &'static str;
    const DISPLAY_NAME: &'static str;

    fn init(&mut self, config: PluginConfig) -> Result<(), PluginError>;
    fn execute_hook(&self, hook: &str, context: &HookContext) -> HookResult;
    fn shutdown(&mut self) -> Result<(), PluginError> { Ok(()) }
    fn health_check(&self) -> bool { true }
}
```

### `PluginConfig`

Configuration passed during initialization:

```rust
// Access raw values
let api_key = config.get_string("api_key");
let timeout = config.get_i64("timeout");
let enabled = config.get_bool("enabled");

// Or parse into typed struct
#[derive(Deserialize)]
struct MyConfig {
    api_key: String,
    timeout: i64,
}
let typed: MyConfig = config.into_typed()?;
```

### `HookContext`

Context passed to each hook execution:

```rust
pub struct HookContext {
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub data: HashMap<String, Value>,  // Hook-specific data
    pub config: HashMap<String, Value>, // Plugin config
}
```

### `HookResult`

Result returned from hook execution:

```rust
// Continue processing
HookResult::continue_flow()

// Stop processing with error
HookResult::stop("Access denied")

// Continue with modified data
HookResult::continue_with_data(json!({"modified": true}))

// Continue with extra metadata
HookResult::continue_flow()
    .with_extra(json!({"require_mfa": true}))
```

## Available Hooks

| Hook | Description |
|------|-------------|
| `pre_auth` | Before authentication |
| `post_auth` | After successful authentication |
| `auth_failed` | After failed authentication |
| `pre_token_issue` | Before token issuance |
| `post_token_issue` | After token issuance |
| `pre_user_create` | Before user creation |
| `post_user_create` | After user creation |
| `pre_user_update` | Before user update |
| `post_user_update` | After user update |
| `pre_user_delete` | Before user deletion |
| `post_user_delete` | After user deletion |
| `pre_access_check` | Before permission check |
| `post_access_check` | After permission check |
| `pre_session_create` | Before session creation |
| `post_session_create` | After session creation |
| `pre_session_end` | Before session termination |
| `post_session_end` | After session termination |
| `pre_mfa_verify` | Before MFA verification |
| `post_mfa_verify` | After MFA verification |
| `pre_password_change` | Before password change |
| `post_password_change` | After password change |

## Building

### Native Plugin (Recommended)

```bash
# Build release version
cargo build --release

# Output locations:
# Linux:   target/release/lib<name>.so
# macOS:   target/release/lib<name>.dylib
# Windows: target/release/<name>.dll
```

### WASM Plugin

```bash
# Add WASM target
rustup target add wasm32-unknown-unknown

# Build
cargo build --release --target wasm32-unknown-unknown

# Output: target/wasm32-unknown-unknown/release/<name>.wasm
```

## Complete Examples

See the `examples/plugins/` directory in the Vaultara repository:

| Example | Description |
|---------|-------------|
| **geo-restriction** | Block/allow access based on geographic location |
| **audit-logger** | Send audit events to external systems |

Each example includes:
- Complete `Cargo.toml` configuration
- Full source code with comments
- Unit tests
- README with installation instructions

## Testing Your Plugin

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_plugin_init() {
        let mut plugin = MyPlugin::default();
        let config = PluginConfig::from_map(
            serde_json::from_value(serde_json::json!({
                "api_key": "test-key"
            })).unwrap()
        );
        
        assert!(plugin.init(config).is_ok());
        assert!(plugin.health_check());
    }

    #[test]
    fn test_hook_execution() {
        let mut plugin = MyPlugin::default();
        plugin.init(PluginConfig::default()).unwrap();
        
        let context = HookContext {
            tenant_id: Uuid::new_v4(),
            user_id: None,
            session_id: None,
            ip_address: Some("10.0.0.1".to_string()),
            user_agent: None,
            data: HashMap::new(),
            config: HashMap::new(),
        };
        
        let result = plugin.execute_hook(hooks::PRE_AUTH, &context);
        assert!(result.continue_processing);
    }
}
```

## License

MIT OR Apache-2.0
