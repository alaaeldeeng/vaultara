# Geo-Restriction Plugin for Vaultara

A complete example plugin demonstrating how to create a native plugin for Vaultara IAM that restricts access based on geographic location.

## Features

- **Country Allowlist** - Only allow access from specific countries
- **Country Blocklist** - Block access from specific countries
- **MFA Requirements** - Require additional verification for specific regions
- **Unknown Location Handling** - Configure behavior when location cannot be determined

## Configuration

```json
{
    "allowed_countries": ["US", "CA", "MX"],
    "blocked_countries": ["KP", "IR"],
    "require_mfa_countries": ["RU", "CN"],
    "allow_unknown": false,
    "blocked_message": "Access denied from your region"
}
```

### Configuration Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `allowed_countries` | `string[]` | `[]` | ISO 3166-1 alpha-2 country codes. If empty, all countries are allowed (except blocked). |
| `blocked_countries` | `string[]` | `[]` | Countries that are always blocked. |
| `require_mfa_countries` | `string[]` | `[]` | Countries that require additional MFA verification. |
| `allow_unknown` | `boolean` | `true` | Whether to allow access when country cannot be determined. |
| `blocked_message` | `string` | `null` | Custom message shown when access is denied. |

## Building

```bash
# Build in release mode (recommended)
cargo build --release

# The plugin will be at:
# Linux:   target/release/libvaultara_plugin_geo_restriction.so
# macOS:   target/release/libvaultara_plugin_geo_restriction.dylib
# Windows: target/release/vaultara_plugin_geo_restriction.dll
```

## Installation

1. Copy the compiled plugin to Vaultara's plugins directory:
   ```bash
   cp target/release/libvaultara_plugin_geo_restriction.so /var/lib/vaultara/plugins/
   ```

2. Install via API:
   ```bash
   curl -X POST https://vaultara.example.com/api/v1/plugins \
     -H "Authorization: Bearer $TOKEN" \
     -H "Content-Type: application/json" \
     -d '{
       "name": "geo-restriction",
       "display_name": "Geographic Access Restriction",
       "runtime": "native",
       "entry_point": "/var/lib/vaultara/plugins/libvaultara_plugin_geo_restriction.so",
       "config_schema": {
         "type": "object",
         "properties": {
           "allowed_countries": {"type": "array", "items": {"type": "string"}},
           "blocked_countries": {"type": "array", "items": {"type": "string"}},
           "require_mfa_countries": {"type": "array", "items": {"type": "string"}},
           "allow_unknown": {"type": "boolean", "default": true}
         }
       }
     }'
   ```

3. Enable for a tenant:
   ```bash
   curl -X POST https://vaultara.example.com/api/v1/tenants/$TENANT_ID/plugins/$PLUGIN_ID \
     -H "Authorization: Bearer $TOKEN" \
     -H "Content-Type: application/json" \
     -d '{
       "config": {
         "allowed_countries": ["US", "CA"],
         "blocked_countries": ["KP"],
         "allow_unknown": false
       }
     }'
   ```

## How It Works

The plugin hooks into several points in the authentication flow:

1. **pre_auth** - Checks geographic restrictions before authentication
2. **pre_session_create** - Validates location before creating a session
3. **pre_access_check** - Verifies location before resource access

When a request comes in, the plugin:
1. Extracts the country code from the request context
2. Checks against blocked countries first
3. If an allowlist is configured, verifies the country is in it
4. Checks if MFA should be required for the country
5. Returns the appropriate result (continue, stop, or require MFA)

## Testing

```bash
cargo test
```

## Development

### Project Structure

```
geo-restriction/
├── Cargo.toml          # Package configuration
├── README.md           # This file
└── src/
    └── lib.rs          # Plugin implementation
```

### Key Components

- **GeoConfig** - Typed configuration struct with serde support
- **GeoRestrictionPlugin** - Main plugin struct implementing `VaultaraPlugin`
- **vaultara_plugin!** macro - Generates FFI exports

### Adding New Features

1. Add configuration options to `GeoConfig`
2. Update the hook handling in `execute_hook()`
3. Add unit tests
4. Rebuild and test with Vaultara

## License

MIT OR Apache-2.0
