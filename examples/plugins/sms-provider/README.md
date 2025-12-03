# SMS Provider Plugin

A Vaultara plugin that provides SMS notification capabilities using a Twilio-style API.

## Features

- Send SMS notifications
- OTP code delivery
- Password reset notifications
- Configurable sender ID and country code

## Building

```bash
cd examples/plugins/sms-provider
cargo build --release
```

The compiled plugin will be at:
- **Linux**: `target/release/libvaultara_plugin_sms_provider.so`
- **macOS**: `target/release/libvaultara_plugin_sms_provider.dylib`
- **Windows**: `target/release/vaultara_plugin_sms_provider.dll`

## Configuration

```json
{
    "api_key": "your-twilio-auth-token",
    "api_url": "https://api.twilio.com/2010-04-01",
    "sender_id": "+15551234567",
    "default_country_code": "+1",
    "account_sid": "your-account-sid",
    "max_retries": 3
}
```

### Configuration Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `api_key` | string | Yes | Twilio Auth Token or equivalent |
| `sender_id` | string | Yes | Phone number or sender name |
| `api_url` | string | No | API endpoint (default: Twilio) |
| `default_country_code` | string | No | Country code for numbers without one |
| `account_sid` | string | No | Twilio Account SID |
| `max_retries` | number | No | Retry attempts for failed sends |

## Hooks

This plugin responds to the following hooks:

- `post_notification` - Handles SMS notification requests
- `post_mfa_challenge` - Sends OTP codes via SMS
- `post_password_reset` - Sends password reset links via SMS

## Installation

1. Build the plugin
2. Copy to your Vaultara plugins directory
3. Configure via the admin API:

```bash
curl -X POST https://vaultara.example.com/api/v1/plugins \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "sms-provider",
    "path": "/plugins/libvaultara_plugin_sms_provider.so",
    "runtime": "native",
    "config": {
      "api_key": "your-api-key",
      "sender_id": "+15551234567"
    }
  }'
```

## Testing

```bash
cargo test
```

## License

MIT OR Apache-2.0
