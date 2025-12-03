<div align="center">

# 🔐 Vaultara

### Enterprise Identity & Access Management

[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](https://www.rust-lang.org/)

**The modern, high-performance alternative to Keycloak**

[Features](#features) • [Quick Start](#quick-start) • [Documentation](docs/) • [Roadmap](ROADMAP.md)

</div>

---

## Why Vaultara?

| | Vaultara | Keycloak | Auth0 |
|---|:---:|:---:|:---:|
| **Performance** | ⚡ Blazing fast (Rust) | 🐢 JVM overhead | ☁️ Cloud latency |
| **Memory Usage** | 💾 ~50MB | 💾 ~500MB+ | N/A |
| **Self-Hosted** | ✅ Full control | ✅ Complex setup | ❌ SaaS only |
| **Multi-Tenant** | ✅ Native | ✅ Realms | ✅ Organizations |
| **LDAP/AD** | ✅ Full support | ✅ Built-in | ✅ Enterprise |
| **Kubernetes Native** | ✅ Webhooks | ⚠️ Operators | ❌ |
| **Open Source** | ✅ MIT/Apache-2.0 | ✅ Apache-2.0 | ❌ Proprietary |
| **Cost** | 💚 Free | 💚 Free | 💰 Per user |

## Features

### 🚀 Built for Enterprise

- **Multi-tenant Architecture** - Complete isolation between organizations
- **High Availability** - Horizontal scaling, no single points of failure
- **Complete Audit Trail** - Immutable logs, entity versioning, compliance-ready
- **Enterprise SSO** - LDAP, Active Directory, SAML, OAuth/OIDC federation

### 🔐 Modern Security

- **OAuth 2.0 / OpenID Connect** - Full specification compliance
- **WebAuthn/Passkeys** - Passwordless authentication
- **TOTP/MFA** - Multi-factor authentication with backup codes
- **ABAC Policies** - Attribute-based access control with Rego-like rules
- **Per-Tenant Security Config** - Custom password policies, lockout rules, IP restrictions

### ☸️ Cloud Native

- **Kubernetes Integration** - Native TokenReview & SubjectAccessReview webhooks
- **Helm Charts** - One-command deployment to any Kubernetes cluster
- **Docker Ready** - Container-first deployment model
- **Generic SMTP** - Works with any email provider

### 🔌 Developer Experience

- **SDKs** - Native libraries for Rust, Python, and Node.js
- **REST API** - Comprehensive API for all operations
- **Webhooks** - Real-time event notifications
- **Plugin System** - Extend with custom authentication providers

## Quick Start

### Docker (Recommended)

```bash
# Start Vaultara with PostgreSQL
docker-compose up -d

# Access the API
curl http://localhost:8080/health
```

### Kubernetes

```bash
# Add Helm repository
helm repo add vaultara https://charts.vaultara.io

# Install Vaultara
helm install vaultara vaultara/vaultara \
  --set config.database.url="postgresql://user:pass@postgres:5432/vaultara"
```

### From Source

```bash
# Clone and build
git clone https://github.com/RustLangES/vaultara
cd vaultara
cargo build --release

# Configure and run
cp .env.example .env
./target/release/vaultara
```

## Integration Examples

### Rust

```rust
use vaultara_sdk::{VaultaraClient, VaultaraConfig};

let client = VaultaraClient::new(
    VaultaraConfig::new("https://vaultara.example.com")
        .with_api_key("your-api-key")
)?;

// Validate token
let user = client.validate_token("access-token").await?;

// Check permission
let allowed = client
    .check_permission("tenant-id", "user-id", "orders", "create")
    .await?;
```

### Python

```python
from vaultara_sdk import VaultaraClient

client = VaultaraClient("https://vaultara.example.com", api_key="your-api-key")

# Validate token
user = client.validate_token("access-token")
if user.valid:
    print(f"Welcome, {user.username}!")

# Check permission
if client.check_permission("tenant-id", "user-id", "orders", "create"):
    print("Permission granted")
```

### Node.js

```javascript
const { VaultaraClient } = require('@vaultara/sdk');

const client = new VaultaraClient({
  baseUrl: 'https://vaultara.example.com',
  apiKey: 'your-api-key'
});

// Validate token
const user = await client.validateToken('access-token');

// Check permission
const allowed = await client.checkPermission('tenant-id', 'user-id', 'orders', 'create');
```

## Use Cases

### 🏢 Enterprise SSO

Centralize authentication across all your applications with single sign-on. Integrate with existing LDAP/Active Directory infrastructure.

### 🔧 Microservices Auth

Secure service-to-service communication with machine tokens. Validate permissions at the edge with minimal latency.

### ☸️ Kubernetes RBAC

Use Vaultara tokens for Kubernetes authentication. Map Vaultara roles to Kubernetes RBAC for unified access control.

### 📱 Mobile & Web Apps

OAuth 2.0 with PKCE for secure mobile authentication. WebAuthn support for passwordless login.

## Documentation

| Document | Description |
|----------|-------------|
| [API Reference](docs/api/README.md) | Complete REST API documentation |
| [Kubernetes Guide](docs/guides/kubernetes.md) | K8s integration setup |
| [Architecture](docs/architecture/) | System design & data model |
| [ROADMAP](ROADMAP.md) | Development roadmap |

## Enterprise Support

Need enterprise features or dedicated support?

- 📧 Email: enterprise@vaultara.io
- 💬 Discord: [Join Community](https://discord.rustlang-es.org)
- 🐛 Issues: [GitHub Issues](https://github.com/RustLangES/vaultara/issues)

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.

---

<div align="center">

**Built with ❤️ in Rust**

</div>
