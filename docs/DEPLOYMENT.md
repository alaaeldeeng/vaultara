# Vaultara Deployment Guide

This guide covers deploying Vaultara in various environments.

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Local Development](#local-development)
3. [Docker Deployment](#docker-deployment)
4. [Production Deployment](#production-deployment)
5. [Configuration](#configuration)
6. [Database Setup](#database-setup)
7. [Security Considerations](#security-considerations)
8. [Monitoring](#monitoring)

## Prerequisites

- Rust 1.70+ (for building from source)
- PostgreSQL 14+
- Docker & Docker Compose (for containerized deployment)

## Local Development

### 1. Clone and Build

```bash
git clone https://github.com/SergioRibera/vaultara.git
cd vaultara
cargo build
```

### 2. Set Up PostgreSQL

```bash
# Using Docker
docker run -d \
  --name vaultara-postgres \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=vaultara \
  -p 5432:5432 \
  postgres:16-alpine

# Or using local PostgreSQL
createdb vaultara
```

### 3. Configure Environment

```bash
cp .env.example .env
# Edit .env with your configuration
```

### 4. Run the Application

```bash
cargo run
```

## Docker Deployment

### Using Docker Compose

```bash
# Start all services
docker-compose up -d

# View logs
docker-compose logs -f vaultara

# Stop services
docker-compose down
```

### Using Docker Only

```bash
# Build the image
docker build -t vaultara:latest .

# Run with external PostgreSQL
docker run -d \
  --name vaultara \
  -p 8080:8080 \
  -e DATABASE_URL=postgres://user:pass@host:5432/vaultara \
  -e JWT_SECRET=your-secure-secret \
  vaultara:latest
```

## Production Deployment

### System Requirements

- **CPU**: 2+ cores recommended
- **Memory**: 512MB minimum, 2GB+ recommended
- **Storage**: 1GB for application, depends on data volume

### 1. Build Release Binary

```bash
cargo build --release
```

The binary will be at `target/release/vaultara`.

### 2. Create System User

```bash
sudo useradd -r -s /bin/false vaultara
```

### 3. Create Systemd Service

```ini
# /etc/systemd/system/vaultara.service
[Unit]
Description=Vaultara IAM Server
After=network.target postgresql.service

[Service]
Type=simple
User=vaultara
Group=vaultara
WorkingDirectory=/opt/vaultara
ExecStart=/opt/vaultara/vaultara
Restart=always
RestartSec=5
Environment=RUST_LOG=info,vaultara=info

[Install]
WantedBy=multi-user.target
```

### 4. Configure Nginx Reverse Proxy

```nginx
upstream vaultara {
    server 127.0.0.1:8080;
}

server {
    listen 443 ssl http2;
    server_name auth.example.com;

    ssl_certificate /etc/letsencrypt/live/auth.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/auth.example.com/privkey.pem;

    location / {
        proxy_pass http://vaultara;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}

server {
    listen 80;
    server_name auth.example.com;
    return 301 https://$server_name$request_uri;
}
```

### 5. Start the Service

```bash
sudo systemctl daemon-reload
sudo systemctl enable vaultara
sudo systemctl start vaultara
```

## Configuration

### Environment Variables

| Variable | Description | Default | Required |
|----------|-------------|---------|----------|
| `SERVER_HOST` | Bind address | `0.0.0.0` | No |
| `SERVER_PORT` | Server port | `8080` | No |
| `EXTERNAL_URL` | Public URL | `http://localhost:8080` | Yes |
| `DATABASE_URL` | PostgreSQL connection | - | Yes |
| `DATABASE_MAX_CONNECTIONS` | Max DB connections | `10` | No |
| `DATABASE_MIN_CONNECTIONS` | Min DB connections | `1` | No |
| `JWT_SECRET` | JWT signing secret | - | Yes |
| `JWT_ISSUER` | JWT issuer claim | Same as EXTERNAL_URL | No |
| `ACCESS_TOKEN_LIFETIME` | Access token TTL (seconds) | `3600` | No |
| `REFRESH_TOKEN_LIFETIME` | Refresh token TTL (seconds) | `86400` | No |
| `ID_TOKEN_LIFETIME` | ID token TTL (seconds) | `3600` | No |
| `AUTHORIZATION_CODE_LIFETIME` | Auth code TTL (seconds) | `300` | No |
| `RUST_LOG` | Log level | `info` | No |

### Example Production Configuration

```bash
# /opt/vaultara/.env

# Server
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
EXTERNAL_URL=https://auth.example.com

# Database
DATABASE_URL=postgres://vaultara:secure_password@localhost:5432/vaultara
DATABASE_MAX_CONNECTIONS=20
DATABASE_MIN_CONNECTIONS=5

# Security
JWT_SECRET=<random-64-character-string>
JWT_ISSUER=https://auth.example.com

# Token Lifetimes
ACCESS_TOKEN_LIFETIME=900
REFRESH_TOKEN_LIFETIME=604800

# Logging
RUST_LOG=info,vaultara=info
```

## Database Setup

### PostgreSQL Configuration

For production, ensure your PostgreSQL is configured for performance:

```ini
# postgresql.conf recommendations
shared_buffers = 256MB
work_mem = 16MB
maintenance_work_mem = 128MB
effective_cache_size = 768MB
random_page_cost = 1.1
effective_io_concurrency = 200
```

### Running Migrations

Migrations run automatically on startup. For manual migration:

```bash
# Using sqlx-cli
cargo install sqlx-cli --no-default-features --features postgres
sqlx migrate run
```

### Backup Strategy

```bash
# Daily backup script
#!/bin/bash
pg_dump -h localhost -U vaultara -d vaultara | gzip > /backups/vaultara-$(date +%Y%m%d).sql.gz
```

## Security Considerations

### JWT Secret

Generate a secure JWT secret:

```bash
openssl rand -base64 64
```

### Database Security

1. Use a dedicated database user with minimal privileges
2. Enable SSL for database connections
3. Regularly rotate database credentials

### Network Security

1. Use HTTPS in production (TLS 1.2+)
2. Configure proper CORS settings
3. Use a reverse proxy (Nginx, Traefik)
4. Implement rate limiting

### Secrets Management

Consider using:
- HashiCorp Vault
- AWS Secrets Manager
- Azure Key Vault
- Kubernetes Secrets

## Monitoring

### Health Checks

- `GET /health` - Application health
- `GET /ready` - Readiness (includes DB check)

### Logging

Configure logging with the `RUST_LOG` environment variable:

```bash
# Development
RUST_LOG=debug,vaultara=trace

# Production
RUST_LOG=info,vaultara=info
```

### Metrics

(Coming soon) Prometheus metrics endpoint at `/metrics`

### Recommended Monitoring Stack

1. **Prometheus** - Metrics collection
2. **Grafana** - Dashboards
3. **Loki** - Log aggregation
4. **AlertManager** - Alerting

## High Availability

For high availability deployments:

1. **Multiple Instances**: Run multiple Vaultara instances behind a load balancer
2. **Database Replication**: Use PostgreSQL streaming replication
3. **Session Sharing**: Sessions are stored in the database, so they work across instances
4. **Key Rotation**: Coordinate key rotation across instances

### Load Balancer Configuration

```nginx
upstream vaultara_cluster {
    least_conn;
    server 10.0.0.1:8080 weight=1;
    server 10.0.0.2:8080 weight=1;
    server 10.0.0.3:8080 weight=1;
}
```

## Troubleshooting

### Common Issues

#### Database Connection Failed

```
Error: Failed to connect to database
```

1. Check DATABASE_URL is correct
2. Verify PostgreSQL is running
3. Check network connectivity
4. Verify credentials

#### JWT Validation Failed

```
Error: Invalid token
```

1. Verify JWT_SECRET matches across restarts
2. Check token expiration
3. Verify issuer claim

#### Migrations Failed

```
Error: Migration failed
```

1. Check database permissions
2. Verify migrations directory exists
3. Check for conflicting schema

### Getting Help

- GitHub Issues: https://github.com/SergioRibera/vaultara/issues
- Documentation: https://github.com/SergioRibera/vaultara/docs
