# Vaultara Types

Shared types for Vaultara IAM platform.

## Overview

This crate provides common types used across the Vaultara ecosystem:

- **Vaultara Server** - Core authentication service
- **Rust SDK** - Native Rust client library
- **Python SDK** - Python bindings via PyO3
- **Node.js SDK** - Node.js bindings via napi-rs
- **Plugin SDK** - Plugin development framework

## Installation

```toml
[dependencies]
vaultara-types = "0.1"
```

## Features

| Feature | Description | Default |
|---------|-------------|---------|
| `serde` | Enable serde serialization/deserialization | ✅ |
| `schema` | Enable JSON schema generation with schemars | ❌ |

## Types

### Token Types

```rust
use vaultara_types::token::*;

// Token validation result
let validation = TokenValidation {
    valid: true,
    user_id: Some("user-123".to_string()),
    username: Some("john".to_string()),
    email: Some("john@example.com".to_string()),
    roles: vec!["admin".to_string()],
    expires_at: Some(chrono::Utc::now()),
    error: None,
};
```

### Permission Types

```rust
use vaultara_types::permission::*;

// Single permission check
let request = PermissionCheckRequest {
    user_id: uuid::Uuid::new_v4(),
    resource: "orders".to_string(),
    action: "create".to_string(),
    context: Default::default(),
};

// Batch permission check
let batch = BatchPermissionRequest {
    user_id: uuid::Uuid::new_v4(),
    permissions: vec![
        Permission { resource: "orders".to_string(), action: "read".to_string() },
        Permission { resource: "orders".to_string(), action: "create".to_string() },
    ],
};
```

### Session Types

```rust
use vaultara_types::session::*;

// Session validation
let session = SessionValidation {
    valid: true,
    session_id: Some("sess-123".to_string()),
    user_id: Some("user-123".to_string()),
    created_at: Some(chrono::Utc::now()),
    expires_at: Some(chrono::Utc::now()),
    error: None,
};
```

### User Types

```rust
use vaultara_types::user::*;

// User information
let user = UserInfo {
    id: "user-123".to_string(),
    username: "johndoe".to_string(),
    email: Some("john@example.com".to_string()),
    first_name: Some("John".to_string()),
    last_name: Some("Doe".to_string()),
    roles: vec!["user".to_string()],
    groups: vec!["engineering".to_string()],
    metadata: Default::default(),
};
```

## Prelude

For convenience, import all common types:

```rust
use vaultara_types::prelude::*;
```

## License

MIT OR Apache-2.0
