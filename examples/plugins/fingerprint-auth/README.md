# Fingerprint Authentication Plugin

A Vaultara plugin that provides biometric fingerprint authentication for high-security environments.

## Features

- MFA enrollment via fingerprint
- Fingerprint-based authentication
- Configurable match threshold
- Failed attempt lockout protection
- Multi-finger enrollment support

## Building

```bash
cd examples/plugins/fingerprint-auth
cargo build --release
```

The compiled plugin will be at:
- **Linux**: `target/release/libvaultara_plugin_fingerprint_auth.so`
- **macOS**: `target/release/libvaultara_plugin_fingerprint_auth.dylib`
- **Windows**: `target/release/vaultara_plugin_fingerprint_auth.dll`

## Configuration

```json
{
    "api_endpoint": "http://localhost:9090",
    "api_key": "your-fingerprint-server-api-key",
    "match_threshold": 80,
    "max_attempts": 3,
    "enrollment_captures": 3,
    "timeout_seconds": 60
}
```

### Configuration Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `api_endpoint` | string | Yes | URL of the fingerprint matching service |
| `api_key` | string | Yes | Authentication key for the service |
| `match_threshold` | number | No | Minimum match score (0-100), default 80 |
| `max_attempts` | number | No | Max failed attempts before lockout |
| `enrollment_captures` | number | No | Captures needed during enrollment |
| `timeout_seconds` | number | No | Capture timeout in seconds |

## Hooks

This plugin responds to the following hooks:

- `pre_mfa_enrollment` - Initiates fingerprint enrollment
- `post_mfa_enrollment` - Verifies and stores fingerprint template
- `pre_auth` - Handles fingerprint-based authentication
- `pre_mfa_verify` - Verifies fingerprint as second factor
- `pre_session_create` - Reports available MFA methods

## How It Works

### Enrollment Flow

1. User requests MFA enrollment with `mfa_type: "fingerprint"`
2. Plugin generates challenge with instructions
3. User provides fingerprint scan
4. Plugin stores template and confirms enrollment

### Authentication Flow

1. User initiates login with `auth_method: "fingerprint"` 
2. Plugin validates fingerprint against stored templates
3. On match, authentication proceeds
4. On failure, attempt is recorded (lockout after max attempts)

## Security Features

- **Lockout Protection**: After 3 failed attempts, user is locked out for 15 minutes
- **Match Threshold**: Configurable minimum similarity score
- **Template Security**: Templates are stored securely (in production, use encrypted database)

## Installation

```bash
curl -X POST https://vaultara.example.com/api/v1/plugins \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "fingerprint-auth",
    "path": "/plugins/libvaultara_plugin_fingerprint_auth.so",
    "runtime": "native",
    "config": {
      "api_endpoint": "http://fingerprint-server:9090",
      "api_key": "your-api-key",
      "match_threshold": 85
    }
  }'
```

## Testing

```bash
cargo test
```

## License

MIT OR Apache-2.0
