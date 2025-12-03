# Audit Logger Plugin for Vaultara

A comprehensive audit logging plugin that captures authentication and authorization events for compliance, security monitoring, and incident investigation.

## Features

- **Multi-destination Logging** - Send logs to webhooks, files, and stdout
- **Event Filtering** - Configure which event categories to capture
- **Privacy Controls** - Optionally exclude IP addresses and user agents
- **Structured JSON Output** - Easy to parse and analyze

## Configuration

```json
{
    "webhook_url": "https://siem.example.com/api/logs",
    "webhook_headers": {
        "Authorization": "Bearer token123",
        "X-Source": "vaultara"
    },
    "log_file": "/var/log/vaultara/audit.json",
    "log_to_stdout": true,
    "include_ip": true,
    "include_user_agent": true,
    "events": ["auth", "session", "access", "user"]
}
```

### Configuration Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `webhook_url` | `string` | `null` | URL to send audit events via HTTP POST |
| `webhook_headers` | `object` | `{}` | Custom headers for webhook requests |
| `log_file` | `string` | `null` | Path to write JSON log entries |
| `log_to_stdout` | `boolean` | `true` | Log to standard output |
| `include_ip` | `boolean` | `true` | Include IP address in logs |
| `include_user_agent` | `boolean` | `true` | Include user agent in logs |
| `events` | `string[]` | `["auth", "session", "access", "user"]` | Event categories to log |

### Event Categories

- `auth` - Authentication events (login, logout, MFA)
- `session` - Session lifecycle (create, destroy)
- `access` - Authorization checks
- `user` - User management (create, update, delete)
- `password` - Password changes and resets
- `mfa` - MFA enrollment and verification
- `token` - Token issuance and validation

## Building

```bash
cargo build --release
```

## Output Format

Each log entry is a JSON object:

```json
{
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "timestamp": "2024-01-15T10:30:00Z",
    "event": "post_auth",
    "category": "auth",
    "tenant_id": "123e4567-e89b-12d3-a456-426614174000",
    "user_id": "987fcdeb-51a2-3bc4-def0-123456789abc",
    "session_id": "abcd1234-5678-90ef-ghij-klmnopqrstuv",
    "ip_address": "192.168.1.100",
    "user_agent": "Mozilla/5.0 ...",
    "outcome": "success",
    "details": {
        "method": "password",
        "mfa_used": true
    }
}
```

## Use Cases

### SIEM Integration

Send all authentication events to your SIEM system:

```json
{
    "webhook_url": "https://splunk.example.com/services/collector/event",
    "webhook_headers": {
        "Authorization": "Splunk HEC-TOKEN"
    },
    "events": ["auth"],
    "log_to_stdout": false
}
```

### Compliance Logging

Log everything for compliance audits:

```json
{
    "log_file": "/var/log/vaultara/audit.json",
    "events": ["auth", "session", "access", "user", "password", "mfa"],
    "include_ip": true,
    "include_user_agent": true
}
```

### Container Environment

Output to stdout for container log aggregation:

```json
{
    "log_to_stdout": true,
    "webhook_url": null,
    "log_file": null
}
```

## Testing

```bash
cargo test
```

## License

MIT OR Apache-2.0
