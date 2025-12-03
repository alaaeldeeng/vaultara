# Plugin Installation Guide

This guide explains how to install, configure, and manage plugins in your Vaultara instance.

## Overview

Vaultara's plugin system allows you to extend the platform with:

- **Custom authentication methods** (biometrics, hardware tokens, SMS OTP)
- **Notification providers** (SMS, Slack, Teams, custom webhooks)
- **Lifecycle hooks** (audit logging, custom workflows)
- **Custom resources** (additional data types and handlers)

## Plugin Types

| Type | Use Case | Example |
|------|----------|---------|
| Native (Rust) | High performance, tight integration | Fingerprint auth, custom MFA |
| WASM | Sandboxed, portable | Cross-platform plugins |

## Installing Plugins

### Method 1: Configuration File

Add plugins to your `config.yaml`:

```yaml
plugins:
  # Native Rust plugin
  - name: fingerprint-auth
    type: native
    path: /opt/vaultara/plugins/libfingerprint_auth.so
    enabled: true
    config:
      api_endpoint: "http://fingerprint-server:9090"
      api_key: "${FINGERPRINT_API_KEY}"
      match_threshold: 80

  # WASM plugin
  - name: custom-validator
    type: wasm
    path: /opt/vaultara/plugins/validator.wasm
    enabled: true
    config:
      strict_mode: true

  # Remote plugin (downloaded at startup)
  - name: twilio-sms
    type: native
    url: https://plugins.vaultara.io/twilio-sms/v1.0.0/linux-amd64
    checksum: sha256:abc123...
    enabled: true
    config:
      api_key: "${TWILIO_API_KEY}"
      sender_id: "+1234567890"
```

### Method 2: API

The plugin management API provides complete control over plugin lifecycle.

#### Global Plugin Management (Admin)

##### List All Plugins

```bash
curl -X GET "https://vaultara.example.com/api/v1/plugins" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

Response:
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "fingerprint-auth",
      "displayName": "Fingerprint Authentication",
      "version": "1.0.0",
      "pluginType": "auth_hook",
      "runtime": "native",
      "status": "enabled",
      "configSchema": { ... },
      "defaultConfig": { ... }
    }
  ],
  "total": 1,
  "page": 1,
  "perPage": 20
}
```

##### Install a Plugin

```bash
curl -X POST "https://vaultara.example.com/api/v1/plugins" \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "manifest": {
      "name": "twilio-sms",
      "displayName": "Twilio SMS Provider",
      "description": "SMS notifications via Twilio",
      "version": "1.0.0",
      "author": "Vaultara",
      "pluginType": "notification",
      "runtime": "native",
      "entryPoint": "/opt/vaultara/plugins/libtwilio_sms.so",
      "configSchema": {
        "type": "object",
        "properties": {
          "api_key": { "type": "string", "title": "API Key" },
          "sender_id": { "type": "string", "title": "Sender ID" }
        },
        "required": ["api_key", "sender_id"]
      },
      "defaultConfig": {},
      "requiredPermissions": ["notifications:send"]
    },
    "isGlobal": false
  }'
```

##### Get Plugin Details

```bash
curl -X GET "https://vaultara.example.com/api/v1/plugins/{plugin_id}" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

##### Enable/Disable Plugin (Global)

```bash
curl -X POST "https://vaultara.example.com/api/v1/plugins/{plugin_id}/status" \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"enabled": true}'
```

##### Get Plugin Configuration Schema

```bash
curl -X GET "https://vaultara.example.com/api/v1/plugins/{plugin_id}/config-schema" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

Response provides JSON Schema for UI form generation.

##### Plugin Health Check

```bash
curl -X GET "https://vaultara.example.com/api/v1/plugins/{plugin_id}/health" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

Response:
```json
{
  "pluginId": "550e8400-e29b-41d4-a716-446655440000",
  "name": "twilio-sms",
  "healthy": true,
  "status": "enabled",
  "lastInvokedAt": "2024-01-15T10:30:00Z",
  "invocationCount": 1523,
  "averageLatencyMs": 45.2
}
```

##### Uninstall Plugin

```bash
curl -X DELETE "https://vaultara.example.com/api/v1/plugins/{plugin_id}" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

#### Tenant Plugin Management

Each tenant can install and configure their own plugins from the globally available plugins.

##### List Available Plugins for Tenant

```bash
curl -X GET "https://vaultara.example.com/api/v1/tenants/{tenant_id}/plugins" \
  -H "Authorization: Bearer $TENANT_TOKEN"
```

Response includes plugin availability and tenant-specific configuration.

##### Install Plugin for Tenant

```bash
curl -X POST "https://vaultara.example.com/api/v1/tenants/{tenant_id}/plugins/{plugin_id}" \
  -H "Authorization: Bearer $TENANT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "config": {
      "api_key": "tenant-specific-key",
      "sender_id": "+1234567890"
    }
  }'
```

##### Update Tenant Plugin Configuration

```bash
curl -X POST "https://vaultara.example.com/api/v1/tenants/{tenant_id}/plugins/{plugin_id}/config" \
  -H "Authorization: Bearer $TENANT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "config": {
      "sender_id": "+0987654321"
    }
  }'
```

##### Enable/Disable Plugin for Tenant

```bash
curl -X POST "https://vaultara.example.com/api/v1/tenants/{tenant_id}/plugins/{plugin_id}/status" \
  -H "Authorization: Bearer $TENANT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"enabled": true, "priority": 10}'
```

The `priority` field determines execution order when multiple plugins handle the same hook.

##### Uninstall Plugin from Tenant

```bash
curl -X DELETE "https://vaultara.example.com/api/v1/tenants/{tenant_id}/plugins/{plugin_id}" \
  -H "Authorization: Bearer $TENANT_TOKEN"
```

### Method 3: Docker/Kubernetes

#### Docker Compose

Mount plugins directory:

```yaml
services:
  vaultara:
    image: rustlanges/vaultara:latest
    volumes:
      - ./plugins:/opt/vaultara/plugins:ro
    environment:
      - VAULTARA_PLUGINS_DIR=/opt/vaultara/plugins
```

#### Kubernetes

Use ConfigMap for plugin configuration:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: vaultara-plugins
data:
  plugins.yaml: |
    plugins:
      - name: fingerprint-auth
        type: native
        path: /plugins/libfingerprint_auth.so
        enabled: true
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: vaultara
spec:
  template:
    spec:
      containers:
        - name: vaultara
          volumeMounts:
            - name: plugins
              mountPath: /plugins
            - name: plugins-config
              mountPath: /etc/vaultara/plugins.yaml
              subPath: plugins.yaml
      volumes:
        - name: plugins
          persistentVolumeClaim:
            claimName: vaultara-plugins
        - name: plugins-config
          configMap:
            name: vaultara-plugins
```

Use init container to download plugins:

```yaml
initContainers:
  - name: download-plugins
    image: curlimages/curl
    command:
      - /bin/sh
      - -c
      - |
        curl -o /plugins/libtwilio_sms.so \
          https://plugins.vaultara.io/twilio-sms/v1.0.0/linux-amd64
    volumeMounts:
      - name: plugins
        mountPath: /plugins
```

## Plugin Configuration

### Environment Variables

Plugin configurations support environment variable substitution:

```yaml
plugins:
  - name: twilio-sms
    config:
      api_key: "${TWILIO_API_KEY}"        # Required env var
      api_url: "${TWILIO_URL:-https://api.twilio.com}"  # With default
```

### Secrets

For sensitive values, use Kubernetes secrets or a secrets manager:

```yaml
# Reference Kubernetes secret
config:
  api_key:
    secretKeyRef:
      name: twilio-credentials
      key: api-key
```

### Per-Tenant Configuration

Override plugin settings per tenant:

```bash
curl -X PUT "https://vaultara.example.com/api/v1/tenants/acme/plugins/twilio-sms/config" \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "sender_id": "+1111111111",
    "message_template": "ACME Corp: Your code is {code}"
  }'
```

## Building Custom Plugins

### Rust (Native)

1. Create a new library project:

```bash
cargo new --lib my-plugin
cd my-plugin
```

2. Add dependencies to `Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
vaultara-plugin-sdk = "0.1"
```

3. Implement your plugin (see [Plugin SDK README](../crates/vaultara-plugin-sdk/README.md))

4. Build:

```bash
cargo build --release
# Output: target/release/libmy_plugin.so
```

### WASM

1. Set up WASM target:

```bash
rustup target add wasm32-unknown-unknown
```

2. Build:

```bash
cargo build --release --target wasm32-unknown-unknown
# Output: target/wasm32-unknown-unknown/release/my_plugin.wasm
```

## Plugin Lifecycle

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Loaded    │────►│ Initialized │────►│   Running   │
└─────────────┘     └─────────────┘     └─────────────┘
                           │                   │
                           │                   │
                           ▼                   ▼
                    ┌─────────────┐     ┌─────────────┐
                    │   Failed    │     │   Stopped   │
                    └─────────────┘     └─────────────┘
```

### States

| State | Description |
|-------|-------------|
| `loaded` | Plugin file loaded into memory |
| `initialized` | Configuration applied successfully |
| `running` | Active and processing requests |
| `stopped` | Disabled or shut down gracefully |
| `failed` | Error during initialization or runtime |

## Health Checks

Check plugin health:

```bash
curl -X GET "https://vaultara.example.com/api/v1/admin/plugins/twilio-sms/health" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

Response:
```json
{
  "name": "twilio-sms",
  "status": "healthy",
  "last_check": "2024-01-15T10:30:00Z",
  "metrics": {
    "requests_total": 1234,
    "requests_failed": 5,
    "avg_latency_ms": 45
  }
}
```

## Troubleshooting

### Common Issues

**Plugin fails to load:**
```
Error: Failed to load plugin: libfingerprint_auth.so
Cause: GLIBC_2.29 not found
```
Solution: Ensure plugin is compiled for your platform/glibc version.

**Configuration error:**
```
Error: Plugin initialization failed
Cause: Missing required config: api_key
```
Solution: Add missing configuration values.

**Plugin crashes:**
- Check Vaultara logs: `docker logs vaultara`
- Enable debug logging: `RUST_LOG=vaultara=debug`
- Check plugin health endpoint

### Debug Mode

Enable plugin debug logging:

```yaml
logging:
  level: debug
  plugins:
    fingerprint-auth: trace
```

### Plugin Logs

View plugin-specific logs:

```bash
# Docker
docker logs vaultara 2>&1 | grep "\[plugin:twilio-sms\]"

# Kubernetes
kubectl logs -l app=vaultara | grep "\[plugin:twilio-sms\]"
```

## Security Considerations

1. **Verify plugin sources** - Only install plugins from trusted sources
2. **Use checksums** - Verify plugin integrity with SHA256 checksums
3. **Least privilege** - Plugins run with limited permissions
4. **Audit logging** - All plugin actions are logged
5. **Sandboxing** - WASM plugins run in a sandboxed environment

## Available Plugins

### Official Plugins

| Plugin | Type | Description |
|--------|------|-------------|
| `twilio-sms` | Notification | SMS via Twilio |
| `slack-notify` | Notification | Slack notifications |
| `fingerprint-auth` | Authentication | Biometric fingerprint |
| `yubikey-auth` | Authentication | YubiKey hardware tokens |
| `audit-logger` | Hook | External audit logging |
| `geo-restriction` | Hook | Geographic access control |

### Community Plugins

Visit [plugins.vaultara.io](https://plugins.vaultara.io) for community plugins.

## Next Steps

- [Plugin SDK Reference](../../crates/vaultara-plugin-sdk/README.md)
- [API Documentation](../API.md)
