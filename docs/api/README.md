# API Reference

This document provides a comprehensive reference for the Vaultara REST API.

## Base URL

All API endpoints are relative to your Vaultara server URL:
```
https://your-vaultara-instance.com
```

## Authentication

Most API endpoints require authentication. Vaultara supports:

1. **Bearer Token** - OAuth2 access tokens
   ```
   Authorization: Bearer <access_token>
   ```

2. **API Key** - For service-to-service communication
   ```
   X-API-Key: <api_key>
   ```

## Response Format

All responses follow a consistent format:

### Success Response
```json
{
  "success": true,
  "data": { ... },
  "message": "optional message"
}
```

### Error Response
```json
{
  "success": false,
  "error": {
    "code": "ERROR_CODE",
    "message": "Human readable message",
    "details": { ... }
  }
}
```

## Endpoints

### OIDC Discovery

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/.well-known/openid-configuration` | OpenID Connect discovery |
| GET | `/.well-known/jwks.json` | JSON Web Key Set |

### OAuth2

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/oauth/authorize` | Authorization endpoint |
| POST | `/oauth/token` | Token endpoint |
| POST | `/oauth/revoke` | Token revocation |
| POST | `/oauth/introspect` | Token introspection |
| GET | `/oauth/userinfo` | UserInfo endpoint |

### Tenants

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants` | List tenants |
| POST | `/api/v1/tenants` | Create tenant |
| GET | `/api/v1/tenants/:id` | Get tenant |
| PUT | `/api/v1/tenants/:id` | Update tenant |
| DELETE | `/api/v1/tenants/:id` | Delete tenant |

### Users

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/users` | List users |
| POST | `/api/v1/tenants/:tenant_id/users` | Create user |
| GET | `/api/v1/tenants/:tenant_id/users/:id` | Get user |
| PUT | `/api/v1/tenants/:tenant_id/users/:id` | Update user |
| DELETE | `/api/v1/tenants/:tenant_id/users/:id` | Delete user |
| GET | `/api/v1/tenants/:tenant_id/users/:id/roles` | Get user roles |
| POST | `/api/v1/tenants/:tenant_id/users/:id/roles` | Assign role |
| DELETE | `/api/v1/tenants/:tenant_id/users/:id/roles/:role_id` | Remove role |

### Roles

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/roles` | List roles |
| POST | `/api/v1/tenants/:tenant_id/roles` | Create role |
| GET | `/api/v1/tenants/:tenant_id/roles/:id` | Get role |
| PUT | `/api/v1/tenants/:tenant_id/roles/:id` | Update role |
| DELETE | `/api/v1/tenants/:tenant_id/roles/:id` | Delete role |
| GET | `/api/v1/tenants/:tenant_id/roles/:id/permissions` | Get role permissions |
| POST | `/api/v1/tenants/:tenant_id/roles/:id/permissions` | Assign permission |
| DELETE | `/api/v1/tenants/:tenant_id/roles/:id/permissions/:perm_id` | Remove permission |

### Permissions

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/permissions` | List permissions |
| POST | `/api/v1/tenants/:tenant_id/permissions` | Create permission |
| GET | `/api/v1/tenants/:tenant_id/permissions/:id` | Get permission |
| PUT | `/api/v1/tenants/:tenant_id/permissions/:id` | Update permission |
| DELETE | `/api/v1/tenants/:tenant_id/permissions/:id` | Delete permission |

### Groups

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/groups` | List groups |
| POST | `/api/v1/tenants/:tenant_id/groups` | Create group |
| GET | `/api/v1/tenants/:tenant_id/groups/:id` | Get group |
| PUT | `/api/v1/tenants/:tenant_id/groups/:id` | Update group |
| DELETE | `/api/v1/tenants/:tenant_id/groups/:id` | Delete group |
| GET | `/api/v1/tenants/:tenant_id/groups/:id/members` | Get group members |
| GET | `/api/v1/tenants/:tenant_id/groups/:id/roles` | Get group roles |

### OAuth Clients

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/clients` | List clients |
| POST | `/api/v1/tenants/:tenant_id/clients` | Create client |
| GET | `/api/v1/tenants/:tenant_id/clients/:id` | Get client |
| PUT | `/api/v1/tenants/:tenant_id/clients/:id` | Update client |
| DELETE | `/api/v1/tenants/:tenant_id/clients/:id` | Delete client |
| POST | `/api/v1/tenants/:tenant_id/clients/:id/secret` | Regenerate secret |

### Sessions

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/sessions` | List sessions |
| DELETE | `/api/v1/tenants/:tenant_id/sessions/:id` | Revoke session |
| GET | `/api/v1/tenants/:tenant_id/users/:user_id/sessions` | Get user sessions |
| DELETE | `/api/v1/tenants/:tenant_id/users/:user_id/sessions` | Revoke all user sessions |

### Integration Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/integration/validate` | Validate access token |
| POST | `/api/v1/tenants/:tenant_id/integration/check-permission` | Check single permission |
| POST | `/api/v1/tenants/:tenant_id/integration/check-permissions` | Batch permission check |
| GET | `/api/v1/tenants/:tenant_id/integration/users/:user_id` | Get user info |
| GET | `/api/v1/integration/session/validate` | Validate session |

### Kubernetes Integration

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/k8s/health` | Webhook health check |
| POST | `/api/v1/k8s/tokenreview` | TokenReview webhook |
| POST | `/api/v1/k8s/authorize` | SubjectAccessReview webhook |

### Statistics & Dashboards

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/stats/overview` | Tenant overview |
| GET | `/api/v1/tenants/:tenant_id/stats/auth` | Authentication stats |
| GET | `/api/v1/tenants/:tenant_id/stats/sessions` | Session stats |
| GET | `/api/v1/tenants/:tenant_id/stats/security` | Security stats |
| GET | `/api/v1/tenants/:tenant_id/stats/dashboard` | Dashboard summary |

### Audit Logs

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/tenants/:tenant_id/audit-logs` | List audit logs |
| GET | `/api/v1/tenants/:tenant_id/audit-logs/:id` | Get audit log entry |

### MFA

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/mfa/totp/setup` | Setup TOTP |
| POST | `/api/v1/mfa/totp/verify` | Verify TOTP setup |
| POST | `/api/v1/mfa/totp/:user_id/verify` | Verify TOTP code |
| DELETE | `/api/v1/mfa/totp/disable` | Disable TOTP |
| GET | `/api/v1/mfa/webauthn/credentials` | Get WebAuthn credentials |
| POST | `/api/v1/mfa/webauthn/register/begin` | Begin WebAuthn registration |
| DELETE | `/api/v1/mfa/webauthn/credentials/:id` | Delete WebAuthn credential |

### Setup

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/setup/check` | Check if setup is required |
| GET | `/setup/status` | Get installation status |
| POST | `/setup` | Perform initial setup |

## Pagination

List endpoints support pagination:

```
GET /api/v1/tenants/:tenant_id/users?page=1&per_page=20
```

Response includes pagination metadata:
```json
{
  "data": [...],
  "pagination": {
    "page": 1,
    "per_page": 20,
    "total": 150,
    "total_pages": 8
  }
}
```

## Rate Limiting

API requests are rate limited. When exceeded, you'll receive:
- Status: `429 Too Many Requests`
- Headers:
  - `X-RateLimit-Limit`: Maximum requests per window
  - `X-RateLimit-Remaining`: Remaining requests
  - `X-RateLimit-Reset`: Unix timestamp when limit resets
