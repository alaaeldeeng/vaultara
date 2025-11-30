# Vaultara API Documentation

This document provides detailed API documentation for Vaultara's RESTful API.

## Base URL

All API endpoints are prefixed with `/api/v1` unless otherwise noted.

## Authentication

Most endpoints require authentication via Bearer token:

```
Authorization: Bearer <access_token>
```

## Response Format

### Success Response

```json
{
  "success": true,
  "data": { ... }
}
```

### Paginated Response

```json
{
  "data": [...],
  "total": 100,
  "page": 1,
  "per_page": 20
}
```

### Error Response

```json
{
  "error": "error_code",
  "message": "Human readable message",
  "details": { ... }
}
```

## Endpoints

---

## Tenants

Tenants (also called Realms) provide multi-tenant isolation.

### List Tenants

`GET /api/v1/tenants`

**Query Parameters:**
- `page` (integer): Page number (default: 1)
- `per_page` (integer): Items per page (default: 20, max: 100)

**Response:**
```json
{
  "data": [
    {
      "id": "uuid",
      "name": "tenant-name",
      "slug": "tenant-slug",
      "display_name": "Tenant Display Name",
      "description": "Description",
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "total": 1,
  "page": 1,
  "per_page": 20
}
```

### Create Tenant

`POST /api/v1/tenants`

**Request Body:**
```json
{
  "name": "my-tenant",
  "slug": "my-tenant",
  "display_name": "My Tenant",
  "description": "Optional description",
  "logo_url": "https://example.com/logo.png",
  "primary_color": "#007bff",
  "mfa_enabled": false,
  "mfa_required": false,
  "password_policy": {
    "min_length": 8,
    "require_uppercase": true,
    "require_lowercase": true,
    "require_number": true,
    "require_special": false
  }
}
```

### Get Tenant

`GET /api/v1/tenants/:tenant_id`

### Update Tenant

`PUT /api/v1/tenants/:tenant_id`

### Delete Tenant

`DELETE /api/v1/tenants/:tenant_id`

---

## Users

### List Users

`GET /api/v1/tenants/:tenant_id/users`

**Query Parameters:**
- `page` (integer): Page number (default: 1)
- `per_page` (integer): Items per page (default: 20, max: 100)

### Create User

`POST /api/v1/tenants/:tenant_id/users`

**Request Body:**
```json
{
  "username": "johndoe",
  "email": "john@example.com",
  "password": "SecurePassword123!",
  "first_name": "John",
  "last_name": "Doe",
  "phone": "+1234567890",
  "locale": "en",
  "timezone": "America/New_York",
  "status": "active",
  "email_verified": false,
  "metadata": {}
}
```

### Get User

`GET /api/v1/tenants/:tenant_id/users/:user_id`

### Update User

`PUT /api/v1/tenants/:tenant_id/users/:user_id`

### Delete User

`DELETE /api/v1/tenants/:tenant_id/users/:user_id`

### Get User Roles

`GET /api/v1/tenants/:tenant_id/users/:user_id/roles`

### Assign Role to User

`POST /api/v1/tenants/:tenant_id/users/:user_id/roles`

**Request Body:**
```json
{
  "role_id": "uuid"
}
```

### Remove Role from User

`DELETE /api/v1/tenants/:tenant_id/users/:user_id/roles/:role_id`

### Get User Groups

`GET /api/v1/tenants/:tenant_id/users/:user_id/groups`

### Assign Group to User

`POST /api/v1/tenants/:tenant_id/users/:user_id/groups`

**Request Body:**
```json
{
  "group_id": "uuid"
}
```

### Remove Group from User

`DELETE /api/v1/tenants/:tenant_id/users/:user_id/groups/:group_id`

---

## Roles

### List Roles

`GET /api/v1/tenants/:tenant_id/roles`

### Create Role

`POST /api/v1/tenants/:tenant_id/roles`

**Request Body:**
```json
{
  "name": "admin",
  "display_name": "Administrator",
  "description": "Full system access",
  "is_composite": false,
  "metadata": {}
}
```

### Get Role

`GET /api/v1/tenants/:tenant_id/roles/:role_id`

### Update Role

`PUT /api/v1/tenants/:tenant_id/roles/:role_id`

### Delete Role

`DELETE /api/v1/tenants/:tenant_id/roles/:role_id`

### Get Role Permissions

`GET /api/v1/tenants/:tenant_id/roles/:role_id/permissions`

### Assign Permission to Role

`POST /api/v1/tenants/:tenant_id/roles/:role_id/permissions`

**Request Body:**
```json
{
  "permission_id": "uuid"
}
```

### Remove Permission from Role

`DELETE /api/v1/tenants/:tenant_id/roles/:role_id/permissions/:permission_id`

---

## Permissions

### List Permissions

`GET /api/v1/tenants/:tenant_id/permissions`

### Create Permission

`POST /api/v1/tenants/:tenant_id/permissions`

**Request Body:**
```json
{
  "name": "users:read",
  "display_name": "Read Users",
  "description": "Permission to read user data",
  "resource": "users",
  "action": "read",
  "conditions": {}
}
```

### Get Permission

`GET /api/v1/tenants/:tenant_id/permissions/:permission_id`

### Update Permission

`PUT /api/v1/tenants/:tenant_id/permissions/:permission_id`

### Delete Permission

`DELETE /api/v1/tenants/:tenant_id/permissions/:permission_id`

---

## Groups

### List Groups

`GET /api/v1/tenants/:tenant_id/groups`

### Create Group

`POST /api/v1/tenants/:tenant_id/groups`

**Request Body:**
```json
{
  "name": "engineering",
  "display_name": "Engineering Team",
  "description": "Software engineering department",
  "parent_id": null,
  "metadata": {}
}
```

### Get Group

`GET /api/v1/tenants/:tenant_id/groups/:group_id`

### Update Group

`PUT /api/v1/tenants/:tenant_id/groups/:group_id`

### Delete Group

`DELETE /api/v1/tenants/:tenant_id/groups/:group_id`

### Get Group Members

`GET /api/v1/tenants/:tenant_id/groups/:group_id/members`

### Get Group Roles

`GET /api/v1/tenants/:tenant_id/groups/:group_id/roles`

### Assign Role to Group

`POST /api/v1/tenants/:tenant_id/groups/:group_id/roles`

**Request Body:**
```json
{
  "role_id": "uuid"
}
```

### Remove Role from Group

`DELETE /api/v1/tenants/:tenant_id/groups/:group_id/roles/:role_id`

---

## OAuth Clients

### List Clients

`GET /api/v1/tenants/:tenant_id/clients`

### Create Client

`POST /api/v1/tenants/:tenant_id/clients`

**Request Body:**
```json
{
  "client_id": "my-app",
  "name": "My Application",
  "description": "Description of my app",
  "is_public": false,
  "redirect_uris": [
    "https://myapp.com/callback",
    "http://localhost:3000/callback"
  ],
  "allowed_grant_types": ["authorization_code", "refresh_token"],
  "allowed_scopes": ["openid", "profile", "email"],
  "default_scopes": ["openid"],
  "require_pkce": true,
  "require_consent": true
}
```

**Response includes `client_secret` which is only shown once:**
```json
{
  "success": true,
  "data": {
    "client": { ... },
    "client_secret": "generated-secret-only-shown-once"
  }
}
```

### Get Client

`GET /api/v1/tenants/:tenant_id/clients/:client_id`

### Update Client

`PUT /api/v1/tenants/:tenant_id/clients/:client_id`

### Delete Client

`DELETE /api/v1/tenants/:tenant_id/clients/:client_id`

### Regenerate Client Secret

`POST /api/v1/tenants/:tenant_id/clients/:client_id/secret`

---

## Sessions

### List Sessions

`GET /api/v1/tenants/:tenant_id/sessions`

### Revoke Session

`DELETE /api/v1/tenants/:tenant_id/sessions/:session_id`

### Get User Sessions

`GET /api/v1/tenants/:tenant_id/users/:user_id/sessions`

### Revoke All User Sessions

`DELETE /api/v1/tenants/:tenant_id/users/:user_id/sessions`

---

## Audit Logs

### List Audit Logs

`GET /api/v1/tenants/:tenant_id/audit-logs`

**Query Parameters:**
- `page` (integer): Page number
- `per_page` (integer): Items per page
- `action` (string): Filter by action type
- `resource_type` (string): Filter by resource type
- `actor_id` (uuid): Filter by actor

### Get Audit Log

`GET /api/v1/tenants/:tenant_id/audit-logs/:log_id`

---

## JWT Keys

### List Keys

`GET /api/v1/tenants/:tenant_id/keys`

### Rotate Keys

`POST /api/v1/tenants/:tenant_id/keys/rotate`

---

## OAuth2 / OpenID Connect Endpoints

These endpoints implement the OAuth 2.0 and OpenID Connect specifications.

### OpenID Configuration

`GET /.well-known/openid-configuration`

Returns the OpenID Connect Discovery document.

### JWKS

`GET /.well-known/jwks.json`

Returns the JSON Web Key Set for token verification.

### Authorization

`GET /oauth/authorize`

**Query Parameters:**
- `response_type` (required): `code`, `token`, or `id_token`
- `client_id` (required): The OAuth client ID
- `redirect_uri` (required): Redirect URI after authorization
- `scope` (optional): Space-separated list of scopes
- `state` (optional): CSRF protection state
- `nonce` (optional): Nonce for ID token
- `code_challenge` (optional): PKCE code challenge
- `code_challenge_method` (optional): `plain` or `S256`

### Token

`POST /oauth/token`

**Content-Type:** `application/x-www-form-urlencoded`

#### Authorization Code Grant

```
grant_type=authorization_code
&code=<authorization_code>
&redirect_uri=<redirect_uri>
&client_id=<client_id>
&client_secret=<client_secret>
&code_verifier=<pkce_code_verifier>
```

#### Refresh Token Grant

```
grant_type=refresh_token
&refresh_token=<refresh_token>
&client_id=<client_id>
&client_secret=<client_secret>
```

#### Client Credentials Grant

```
grant_type=client_credentials
&client_id=<client_id>
&client_secret=<client_secret>
&scope=<requested_scopes>
```

#### Password Grant

```
grant_type=password
&username=<username>
&password=<password>
&client_id=<client_id>
&scope=<requested_scopes>
```

**Response:**
```json
{
  "access_token": "eyJ...",
  "token_type": "Bearer",
  "expires_in": 3600,
  "refresh_token": "eyJ...",
  "id_token": "eyJ...",
  "scope": "openid profile email"
}
```

### Token Revocation

`POST /oauth/revoke`

```
token=<token>
&token_type_hint=refresh_token
&client_id=<client_id>
&client_secret=<client_secret>
```

### Token Introspection

`POST /oauth/introspect`

```
token=<token>
&token_type_hint=access_token
&client_id=<client_id>
&client_secret=<client_secret>
```

**Response:**
```json
{
  "active": true,
  "scope": "openid profile email",
  "client_id": "my-app",
  "token_type": "Bearer",
  "exp": 1234567890,
  "iat": 1234564290,
  "sub": "user-uuid",
  "aud": "my-app",
  "iss": "https://auth.example.com"
}
```

### UserInfo

`GET /oauth/userinfo`

**Headers:**
```
Authorization: Bearer <access_token>
```

**Response:**
```json
{
  "sub": "user-uuid",
  "name": "John Doe",
  "given_name": "John",
  "family_name": "Doe",
  "preferred_username": "johndoe",
  "email": "john@example.com",
  "email_verified": true,
  "phone_number": "+1234567890",
  "phone_number_verified": false,
  "locale": "en",
  "zoneinfo": "America/New_York",
  "updated_at": 1234567890
}
```

---

## Error Codes

| Code | HTTP Status | Description |
|------|-------------|-------------|
| `bad_request` | 400 | Invalid request parameters |
| `unauthorized` | 401 | Missing or invalid authentication |
| `forbidden` | 403 | Insufficient permissions |
| `not_found` | 404 | Resource not found |
| `conflict` | 409 | Resource conflict (e.g., duplicate) |
| `validation_error` | 422 | Validation failed |
| `internal_error` | 500 | Internal server error |

---

## Health & Monitoring Endpoints

### Health Check

`GET /health`

Simple health check - returns OK if server is running.

**Response:**
```json
{
  "status": "healthy",
  "version": "0.1.0"
}
```

### Readiness Check

`GET /ready`

Checks if the server is ready to accept requests (includes database connectivity check).

**Response:**
```json
{
  "status": "ready",
  "database": "connected",
  "latency_ms": 5
}
```

### Liveness Check

`GET /live`

Kubernetes-style liveness probe.

**Response:**
```json
{
  "status": "alive",
  "uptime_seconds": 3600
}
```

### Detailed Health Check

`GET /health/detailed`

Comprehensive health check with all component statuses.

**Response:**
```json
{
  "status": "healthy",
  "version": "0.1.0",
  "components": {
    "database": {
      "status": "healthy",
      "latency_ms": 5
    },
    "email": {
      "status": "configured",
      "details": "provider: smtp"
    }
  },
  "info": {
    "server_time": "2024-01-01T00:00:00Z",
    "environment": "production"
  }
}
```

### Prometheus Metrics

`GET /metrics`

Returns Prometheus-compatible metrics.

**Response (text/plain):**
```
# HELP vaultara_info Vaultara server information
# TYPE vaultara_info gauge
vaultara_info{version="0.1.0"} 1

# HELP vaultara_db_pool_size Current database connection pool size
# TYPE vaultara_db_pool_size gauge
vaultara_db_pool_size 10

# HELP vaultara_tenants_total Total number of active tenants
# TYPE vaultara_tenants_total gauge
vaultara_tenants_total 5

# HELP vaultara_users_total Total number of users across all tenants
# TYPE vaultara_users_total gauge
vaultara_users_total 100

# HELP vaultara_sessions_active Number of active sessions
# TYPE vaultara_sessions_active gauge
vaultara_sessions_active 25

# HELP vaultara_uptime_seconds Server uptime in seconds
# TYPE vaultara_uptime_seconds counter
vaultara_uptime_seconds 3600
```

---

## API Documentation

### Swagger UI

`GET /api/v1/docs`

Interactive Swagger UI for exploring the API.

### OpenAPI Schema

`GET /api/v1/docs/openapi.json`

Returns the OpenAPI 3.1 schema definition in JSON format.
