-- Enterprise features migration for Vaultara IAM
-- Includes: LDAP/AD support, Tenant security configuration, Plugin system foundation, Kubernetes integration

-- ============================================
-- LDAP/ACTIVE DIRECTORY CONFIGURATION
-- ============================================

-- Add LDAP-specific fields to identity_providers
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_host VARCHAR(255);
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_port INTEGER DEFAULT 389;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_use_ssl BOOLEAN DEFAULT false;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_use_starttls BOOLEAN DEFAULT false;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_bind_dn TEXT;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_bind_password_encrypted TEXT;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_base_dn TEXT;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_user_search_base TEXT;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_user_search_filter VARCHAR(500) DEFAULT '(&(objectClass=person)(|(uid={0})(mail={0})))';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_group_search_base TEXT;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_group_search_filter VARCHAR(500) DEFAULT '(&(objectClass=groupOfNames)(member={0}))';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_user_object_class VARCHAR(100) DEFAULT 'inetOrgPerson';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_group_object_class VARCHAR(100) DEFAULT 'groupOfNames';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_uuid_attribute VARCHAR(100) DEFAULT 'entryUUID';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_username_attribute VARCHAR(100) DEFAULT 'uid';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_email_attribute VARCHAR(100) DEFAULT 'mail';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_first_name_attribute VARCHAR(100) DEFAULT 'givenName';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_last_name_attribute VARCHAR(100) DEFAULT 'sn';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_group_name_attribute VARCHAR(100) DEFAULT 'cn';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_member_attribute VARCHAR(100) DEFAULT 'member';
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_connection_timeout_seconds INTEGER DEFAULT 10;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_read_timeout_seconds INTEGER DEFAULT 30;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_sync_interval_minutes INTEGER DEFAULT 60;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_last_sync_at TIMESTAMPTZ;
ALTER TABLE identity_providers ADD COLUMN IF NOT EXISTS ldap_sync_status VARCHAR(50) DEFAULT 'never';

-- ============================================
-- TENANT SECURITY CONFIGURATION
-- ============================================

-- Add security configuration columns to tenants
ALTER TABLE tenants ADD COLUMN IF NOT EXISTS security_config JSONB DEFAULT '{
    "password_rotation_days": 0,
    "password_history_count": 0,
    "session_idle_timeout_minutes": 30,
    "session_absolute_timeout_hours": 24,
    "max_concurrent_sessions": 0,
    "require_password_change_on_first_login": false,
    "lockout_threshold": 5,
    "lockout_duration_minutes": 30,
    "social_reauth_frequency_hours": 0,
    "mfa_grace_period_days": 0,
    "api_rate_limit_per_minute": 1000,
    "allowed_ip_ranges": [],
    "blocked_ip_ranges": [],
    "trusted_proxies": []
}';

-- Email template configurations per tenant
CREATE TABLE IF NOT EXISTS email_templates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Template identification
    template_type VARCHAR(100) NOT NULL, -- 'password_reset', 'email_verification', 'welcome', 'login_alert', etc.
    name VARCHAR(255) NOT NULL,
    description TEXT,
    
    -- Template content
    subject VARCHAR(500) NOT NULL,
    body_text TEXT NOT NULL,
    body_html TEXT,
    
    -- Variables available in template (for documentation)
    available_variables JSONB DEFAULT '[]',
    
    -- Status
    is_active BOOLEAN DEFAULT true,
    is_default BOOLEAN DEFAULT false,
    
    -- Localization
    locale VARCHAR(10) DEFAULT 'en',
    
    -- Audit
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_template_type_per_tenant_locale UNIQUE (tenant_id, template_type, locale)
);

CREATE INDEX idx_email_templates_tenant ON email_templates(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_email_templates_type ON email_templates(template_type) WHERE deleted_at IS NULL;

-- Triggers for email_templates
CREATE TRIGGER update_email_templates_updated_at BEFORE UPDATE ON email_templates FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER increment_email_templates_version BEFORE UPDATE ON email_templates FOR EACH ROW EXECUTE FUNCTION increment_version();

-- ============================================
-- KUBERNETES INTEGRATION
-- ============================================

-- Service accounts for Kubernetes integration
CREATE TABLE IF NOT EXISTS service_accounts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Service account info
    name VARCHAR(255) NOT NULL,
    description TEXT,
    
    -- Credentials
    client_id VARCHAR(255) NOT NULL UNIQUE,
    client_secret_hash VARCHAR(255) NOT NULL,
    
    -- Kubernetes-specific
    namespace VARCHAR(255),
    service_account_name VARCHAR(255),
    
    -- Token configuration
    token_lifetime_seconds INTEGER DEFAULT 3600,
    allowed_scopes TEXT[] DEFAULT '{}',
    
    -- Status
    is_enabled BOOLEAN DEFAULT true,
    last_used_at TIMESTAMPTZ,
    
    -- Audit
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_service_account_name_per_tenant UNIQUE (tenant_id, name)
);

CREATE INDEX idx_service_accounts_tenant ON service_accounts(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_service_accounts_client_id ON service_accounts(client_id) WHERE deleted_at IS NULL;

-- Service account roles mapping
CREATE TABLE IF NOT EXISTS service_account_roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    service_account_id UUID NOT NULL REFERENCES service_accounts(id),
    role_id UUID NOT NULL REFERENCES roles(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_service_account_role UNIQUE (service_account_id, role_id)
);

CREATE INDEX idx_service_account_roles_sa ON service_account_roles(service_account_id);
CREATE INDEX idx_service_account_roles_role ON service_account_roles(role_id);

-- Token review cache for Kubernetes
CREATE TABLE IF NOT EXISTS token_review_cache (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    
    -- User info
    user_id UUID,
    service_account_id UUID,
    tenant_id UUID NOT NULL,
    
    -- Token details
    username VARCHAR(255) NOT NULL,
    groups TEXT[] DEFAULT '{}',
    extra JSONB DEFAULT '{}',
    
    -- Validity
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_token_review_cache_token ON token_review_cache(token_hash);
CREATE INDEX idx_token_review_cache_expires ON token_review_cache(expires_at);

-- ============================================
-- PLUGIN SYSTEM FOUNDATION
-- ============================================

CREATE TYPE plugin_type AS ENUM ('auth_hook', 'event_listener', 'identity_provider', 'policy_engine', 'storage', 'notification');
CREATE TYPE plugin_status AS ENUM ('enabled', 'disabled', 'error', 'installing', 'uninstalling');
CREATE TYPE plugin_runtime AS ENUM ('native', 'wasm');

CREATE TABLE IF NOT EXISTS plugins (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    
    -- Plugin identity
    name VARCHAR(255) NOT NULL UNIQUE,
    display_name VARCHAR(255),
    description TEXT,
    version VARCHAR(50) NOT NULL,
    author VARCHAR(255),
    homepage_url TEXT,
    
    -- Plugin type and runtime
    plugin_type plugin_type NOT NULL,
    runtime plugin_runtime NOT NULL DEFAULT 'native',
    
    -- Configuration
    config_schema JSONB DEFAULT '{}', -- JSON Schema for plugin configuration
    default_config JSONB DEFAULT '{}',
    
    -- Entry point
    entry_point TEXT NOT NULL, -- Path to plugin binary/script or WASM module
    
    -- Capabilities required
    required_permissions TEXT[] DEFAULT '{}',
    
    -- Status
    status plugin_status NOT NULL DEFAULT 'disabled',
    error_message TEXT,
    
    -- Metrics
    invocation_count BIGINT DEFAULT 0,
    last_invoked_at TIMESTAMPTZ,
    average_latency_ms DOUBLE PRECISION DEFAULT 0,
    
    -- Audit
    installed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    installed_by UUID
);

CREATE INDEX idx_plugins_type ON plugins(plugin_type);
CREATE INDEX idx_plugins_status ON plugins(status);

-- Plugin instances (per-tenant configuration)
CREATE TABLE IF NOT EXISTS plugin_instances (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    plugin_id UUID NOT NULL REFERENCES plugins(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Configuration (overrides default_config)
    config JSONB DEFAULT '{}',
    
    -- Status
    is_enabled BOOLEAN DEFAULT true,
    priority INTEGER DEFAULT 0, -- For ordering when multiple plugins of same type
    
    -- Audit
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_plugin_instance_per_tenant UNIQUE (plugin_id, tenant_id)
);

CREATE INDEX idx_plugin_instances_plugin ON plugin_instances(plugin_id);
CREATE INDEX idx_plugin_instances_tenant ON plugin_instances(tenant_id);

-- Plugin event log
CREATE TABLE IF NOT EXISTS plugin_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    plugin_id UUID NOT NULL REFERENCES plugins(id),
    tenant_id UUID REFERENCES tenants(id),
    
    -- Event details
    event_type VARCHAR(100) NOT NULL,
    event_data JSONB DEFAULT '{}',
    
    -- Execution info
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    duration_ms INTEGER,
    
    -- Result
    success BOOLEAN,
    error_message TEXT,
    result_data JSONB DEFAULT '{}',
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_plugin_events_plugin ON plugin_events(plugin_id);
CREATE INDEX idx_plugin_events_tenant ON plugin_events(tenant_id);
CREATE INDEX idx_plugin_events_created ON plugin_events(created_at);

-- ============================================
-- API KEYS FOR SDK/INTEGRATION
-- ============================================

CREATE TABLE IF NOT EXISTS api_keys (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Key identity
    name VARCHAR(255) NOT NULL,
    description TEXT,
    key_prefix VARCHAR(20) NOT NULL, -- e.g., "vlt_" for display purposes
    key_hash VARCHAR(255) NOT NULL UNIQUE,
    
    -- Permissions
    scopes TEXT[] DEFAULT '{}', -- e.g., ['read:users', 'write:users']
    allowed_resources TEXT[] DEFAULT '{}', -- Resource patterns this key can access
    
    -- Rate limiting
    rate_limit_per_minute INTEGER DEFAULT 1000,
    rate_limit_per_hour INTEGER DEFAULT 10000,
    
    -- IP restrictions
    allowed_ips TEXT[] DEFAULT '{}',
    
    -- Validity
    expires_at TIMESTAMPTZ,
    
    -- Status
    is_enabled BOOLEAN DEFAULT true,
    last_used_at TIMESTAMPTZ,
    last_used_ip INET,
    use_count BIGINT DEFAULT 0,
    
    -- Audit
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    revoked_at TIMESTAMPTZ,
    revoked_by UUID,
    revoke_reason TEXT,
    
    CONSTRAINT unique_api_key_name_per_tenant UNIQUE (tenant_id, name)
);

CREATE INDEX idx_api_keys_tenant ON api_keys(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_api_keys_hash ON api_keys(key_hash) WHERE deleted_at IS NULL;

-- ============================================
-- WEBHOOKS FOR EVENT NOTIFICATIONS
-- ============================================

CREATE TYPE webhook_status AS ENUM ('active', 'inactive', 'failing', 'disabled');

CREATE TABLE IF NOT EXISTS webhooks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Webhook config
    name VARCHAR(255) NOT NULL,
    description TEXT,
    url TEXT NOT NULL,
    
    -- Authentication
    secret_hash VARCHAR(255), -- For signing payloads
    auth_header VARCHAR(255), -- Custom auth header value
    
    -- Events to trigger
    events TEXT[] NOT NULL DEFAULT '{}', -- e.g., ['user.created', 'user.login', 'session.ended']
    
    -- Filtering
    filter_expression TEXT, -- Optional JSONPath or similar filter
    
    -- Status
    status webhook_status NOT NULL DEFAULT 'active',
    
    -- Retry configuration
    max_retries INTEGER DEFAULT 3,
    retry_delay_seconds INTEGER DEFAULT 60,
    timeout_seconds INTEGER DEFAULT 30,
    
    -- Metrics
    success_count BIGINT DEFAULT 0,
    failure_count BIGINT DEFAULT 0,
    last_triggered_at TIMESTAMPTZ,
    last_success_at TIMESTAMPTZ,
    last_failure_at TIMESTAMPTZ,
    last_error TEXT,
    
    -- Audit
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_webhook_name_per_tenant UNIQUE (tenant_id, name)
);

CREATE INDEX idx_webhooks_tenant ON webhooks(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_webhooks_status ON webhooks(status) WHERE deleted_at IS NULL;

-- Webhook delivery log
CREATE TABLE IF NOT EXISTS webhook_deliveries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    webhook_id UUID NOT NULL REFERENCES webhooks(id),
    
    -- Event info
    event_type VARCHAR(100) NOT NULL,
    event_id UUID NOT NULL,
    payload JSONB NOT NULL,
    
    -- Delivery attempt info
    attempt_number INTEGER NOT NULL DEFAULT 1,
    
    -- Request/Response
    request_headers JSONB DEFAULT '{}',
    response_status INTEGER,
    response_headers JSONB DEFAULT '{}',
    response_body TEXT,
    
    -- Timing
    sent_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    duration_ms INTEGER,
    
    -- Result
    success BOOLEAN NOT NULL DEFAULT false,
    error_message TEXT,
    
    -- Next retry
    next_retry_at TIMESTAMPTZ
);

CREATE INDEX idx_webhook_deliveries_webhook ON webhook_deliveries(webhook_id);
CREATE INDEX idx_webhook_deliveries_event ON webhook_deliveries(event_id);
CREATE INDEX idx_webhook_deliveries_retry ON webhook_deliveries(next_retry_at) WHERE NOT success;

-- Triggers
CREATE TRIGGER update_webhooks_updated_at BEFORE UPDATE ON webhooks FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER increment_webhooks_version BEFORE UPDATE ON webhooks FOR EACH ROW EXECUTE FUNCTION increment_version();

-- ============================================
-- LDAP SYNC STATUS
-- ============================================

CREATE TABLE IF NOT EXISTS ldap_sync_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    identity_provider_id UUID NOT NULL REFERENCES identity_providers(id),
    
    -- Sync details
    sync_type VARCHAR(50) NOT NULL, -- 'full', 'incremental', 'manual'
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    
    -- Results
    users_synced INTEGER DEFAULT 0,
    users_created INTEGER DEFAULT 0,
    users_updated INTEGER DEFAULT 0,
    users_disabled INTEGER DEFAULT 0,
    groups_synced INTEGER DEFAULT 0,
    groups_created INTEGER DEFAULT 0,
    groups_updated INTEGER DEFAULT 0,
    
    -- Status
    success BOOLEAN,
    error_message TEXT,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ldap_sync_logs_provider ON ldap_sync_logs(identity_provider_id);
CREATE INDEX idx_ldap_sync_logs_started ON ldap_sync_logs(started_at);

-- Add new audit actions for enterprise features
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'ldap_sync';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'api_key_create';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'api_key_revoke';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'webhook_trigger';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'plugin_install';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'plugin_configure';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'k8s_token_review';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'service_account_auth';
