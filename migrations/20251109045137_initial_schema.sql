-- Initial schema for Vaultara IAM
-- Tenant/Realm table - supports multi-tenancy

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- Enum types
CREATE TYPE user_status AS ENUM ('active', 'inactive', 'suspended', 'pending_verification');
CREATE TYPE token_type AS ENUM ('access', 'refresh', 'authorization_code', 'id_token');
CREATE TYPE grant_type AS ENUM ('authorization_code', 'client_credentials', 'password', 'refresh_token', 'implicit');
CREATE TYPE mfa_type AS ENUM ('totp', 'sms', 'email', 'webauthn');
CREATE TYPE audit_action AS ENUM ('create', 'update', 'delete', 'login', 'logout', 'token_issued', 'token_revoked', 'password_change', 'mfa_enabled', 'mfa_disabled');

-- ============================================
-- TENANTS / REALMS
-- ============================================
CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(100) NOT NULL UNIQUE,
    display_name VARCHAR(255),
    description TEXT,
    
    -- Branding
    logo_url TEXT,
    primary_color VARCHAR(7),
    
    -- Settings
    settings JSONB DEFAULT '{}',
    
    -- Token configuration
    access_token_lifetime_seconds INTEGER DEFAULT 3600,
    refresh_token_lifetime_seconds INTEGER DEFAULT 86400,
    id_token_lifetime_seconds INTEGER DEFAULT 3600,
    authorization_code_lifetime_seconds INTEGER DEFAULT 300,
    
    -- Security settings
    password_policy JSONB DEFAULT '{"min_length": 8, "require_uppercase": true, "require_lowercase": true, "require_number": true, "require_special": false}',
    mfa_enabled BOOLEAN DEFAULT false,
    mfa_required BOOLEAN DEFAULT false,
    
    -- Audit & versioning
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID
);

CREATE INDEX idx_tenants_slug ON tenants(slug) WHERE deleted_at IS NULL;
CREATE INDEX idx_tenants_deleted ON tenants(deleted_at) WHERE deleted_at IS NOT NULL;

-- ============================================
-- USERS
-- ============================================
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Identity
    username VARCHAR(255) NOT NULL,
    email VARCHAR(255) NOT NULL,
    email_verified BOOLEAN DEFAULT false,
    phone VARCHAR(50),
    phone_verified BOOLEAN DEFAULT false,
    
    -- Authentication
    password_hash VARCHAR(255),
    password_changed_at TIMESTAMPTZ,
    
    -- Profile
    first_name VARCHAR(100),
    last_name VARCHAR(100),
    display_name VARCHAR(255),
    avatar_url TEXT,
    locale VARCHAR(10) DEFAULT 'en',
    timezone VARCHAR(50) DEFAULT 'UTC',
    
    -- Status
    status user_status NOT NULL DEFAULT 'pending_verification',
    
    -- MFA
    mfa_enabled BOOLEAN DEFAULT false,
    mfa_secret VARCHAR(255),
    mfa_type mfa_type,
    mfa_recovery_codes TEXT[],
    
    -- Metadata
    metadata JSONB DEFAULT '{}',
    
    -- Lockout
    failed_login_attempts INTEGER DEFAULT 0,
    locked_until TIMESTAMPTZ,
    last_login_at TIMESTAMPTZ,
    last_login_ip INET,
    
    -- Audit & versioning
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_user_email_per_tenant UNIQUE (tenant_id, email),
    CONSTRAINT unique_user_username_per_tenant UNIQUE (tenant_id, username)
);

CREATE INDEX idx_users_tenant ON users(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_users_email ON users(email) WHERE deleted_at IS NULL;
CREATE INDEX idx_users_username ON users(username) WHERE deleted_at IS NULL;
CREATE INDEX idx_users_status ON users(status) WHERE deleted_at IS NULL;

-- ============================================
-- ROLES
-- ============================================
CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    name VARCHAR(100) NOT NULL,
    display_name VARCHAR(255),
    description TEXT,
    
    -- System role flag (cannot be deleted)
    is_system BOOLEAN DEFAULT false,
    
    -- Composite roles
    is_composite BOOLEAN DEFAULT false,
    
    -- Metadata
    metadata JSONB DEFAULT '{}',
    
    -- Audit & versioning
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_role_name_per_tenant UNIQUE (tenant_id, name)
);

CREATE INDEX idx_roles_tenant ON roles(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_roles_name ON roles(name) WHERE deleted_at IS NULL;

-- ============================================
-- PERMISSIONS
-- ============================================
CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    name VARCHAR(100) NOT NULL,
    display_name VARCHAR(255),
    description TEXT,
    
    -- Resource and action for fine-grained access
    resource VARCHAR(100) NOT NULL,
    action VARCHAR(50) NOT NULL,
    
    -- Conditions for ABAC
    conditions JSONB DEFAULT '{}',
    
    -- Audit & versioning
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_permission_name_per_tenant UNIQUE (tenant_id, name),
    CONSTRAINT unique_permission_resource_action UNIQUE (tenant_id, resource, action)
);

CREATE INDEX idx_permissions_tenant ON permissions(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_permissions_resource ON permissions(resource) WHERE deleted_at IS NULL;

-- ============================================
-- GROUPS
-- ============================================
CREATE TABLE groups (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    parent_id UUID REFERENCES groups(id),
    
    name VARCHAR(100) NOT NULL,
    display_name VARCHAR(255),
    description TEXT,
    
    -- Path for hierarchical queries
    path TEXT NOT NULL,
    
    -- Metadata
    metadata JSONB DEFAULT '{}',
    
    -- Audit & versioning
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_group_name_per_parent UNIQUE (tenant_id, parent_id, name)
);

CREATE INDEX idx_groups_tenant ON groups(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_groups_parent ON groups(parent_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_groups_path ON groups(path) WHERE deleted_at IS NULL;

-- ============================================
-- ROLE-PERMISSION MAPPING
-- ============================================
CREATE TABLE role_permissions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    role_id UUID NOT NULL REFERENCES roles(id),
    permission_id UUID NOT NULL REFERENCES permissions(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_role_permission UNIQUE (role_id, permission_id)
);

CREATE INDEX idx_role_permissions_role ON role_permissions(role_id);
CREATE INDEX idx_role_permissions_permission ON role_permissions(permission_id);

-- ============================================
-- USER-ROLE MAPPING
-- ============================================
CREATE TABLE user_roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    role_id UUID NOT NULL REFERENCES roles(id),
    
    -- Temporal assignment
    valid_from TIMESTAMPTZ DEFAULT NOW(),
    valid_until TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_user_role UNIQUE (user_id, role_id)
);

CREATE INDEX idx_user_roles_user ON user_roles(user_id);
CREATE INDEX idx_user_roles_role ON user_roles(role_id);

-- ============================================
-- USER-GROUP MAPPING
-- ============================================
CREATE TABLE user_groups (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    group_id UUID NOT NULL REFERENCES groups(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_user_group UNIQUE (user_id, group_id)
);

CREATE INDEX idx_user_groups_user ON user_groups(user_id);
CREATE INDEX idx_user_groups_group ON user_groups(group_id);

-- ============================================
-- GROUP-ROLE MAPPING
-- ============================================
CREATE TABLE group_roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    group_id UUID NOT NULL REFERENCES groups(id),
    role_id UUID NOT NULL REFERENCES roles(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_group_role UNIQUE (group_id, role_id)
);

CREATE INDEX idx_group_roles_group ON group_roles(group_id);
CREATE INDEX idx_group_roles_role ON group_roles(role_id);

-- ============================================
-- COMPOSITE ROLES (Role contains other roles)
-- ============================================
CREATE TABLE composite_roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    parent_role_id UUID NOT NULL REFERENCES roles(id),
    child_role_id UUID NOT NULL REFERENCES roles(id),
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_composite_role UNIQUE (parent_role_id, child_role_id),
    CONSTRAINT no_self_composite CHECK (parent_role_id != child_role_id)
);

CREATE INDEX idx_composite_roles_parent ON composite_roles(parent_role_id);
CREATE INDEX idx_composite_roles_child ON composite_roles(child_role_id);

-- ============================================
-- OAUTH2 CLIENTS
-- ============================================
CREATE TABLE oauth_clients (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Client credentials
    client_id VARCHAR(255) NOT NULL,
    client_secret_hash VARCHAR(255),
    
    -- Client info
    name VARCHAR(255) NOT NULL,
    description TEXT,
    logo_url TEXT,
    
    -- Client type
    is_public BOOLEAN DEFAULT false,
    is_enabled BOOLEAN DEFAULT true,
    
    -- OAuth2 configuration
    redirect_uris TEXT[] NOT NULL DEFAULT '{}',
    allowed_grant_types grant_type[] NOT NULL DEFAULT '{authorization_code}',
    allowed_scopes TEXT[] NOT NULL DEFAULT '{openid, profile, email}',
    default_scopes TEXT[] DEFAULT '{openid}',
    
    -- PKCE
    require_pkce BOOLEAN DEFAULT true,
    
    -- Token configuration (override tenant defaults)
    access_token_lifetime_seconds INTEGER,
    refresh_token_lifetime_seconds INTEGER,
    
    -- Consent
    require_consent BOOLEAN DEFAULT true,
    
    -- URLs
    homepage_url TEXT,
    terms_url TEXT,
    privacy_url TEXT,
    
    -- Metadata
    metadata JSONB DEFAULT '{}',
    
    -- Audit & versioning
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_client_id_per_tenant UNIQUE (tenant_id, client_id)
);

CREATE INDEX idx_oauth_clients_tenant ON oauth_clients(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_oauth_clients_client_id ON oauth_clients(client_id) WHERE deleted_at IS NULL;

-- ============================================
-- AUTHORIZATION CODES (for OAuth2 flow)
-- ============================================
CREATE TABLE authorization_codes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    code_hash VARCHAR(255) NOT NULL UNIQUE,
    
    client_id UUID NOT NULL REFERENCES oauth_clients(id),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Authorization details
    redirect_uri TEXT NOT NULL,
    scopes TEXT[] NOT NULL,
    
    -- PKCE
    code_challenge VARCHAR(255),
    code_challenge_method VARCHAR(10),
    
    -- Nonce for OIDC
    nonce VARCHAR(255),
    
    -- State
    state VARCHAR(255),
    
    -- Expiration
    expires_at TIMESTAMPTZ NOT NULL,
    
    -- Usage
    used_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_auth_codes_code ON authorization_codes(code_hash);
CREATE INDEX idx_auth_codes_expires ON authorization_codes(expires_at);

-- ============================================
-- REFRESH TOKENS
-- ============================================
CREATE TABLE refresh_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    
    client_id UUID NOT NULL REFERENCES oauth_clients(id),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Token details
    scopes TEXT[] NOT NULL,
    
    -- Token family for rotation detection
    family_id UUID NOT NULL,
    generation INTEGER NOT NULL DEFAULT 0,
    
    -- Expiration
    expires_at TIMESTAMPTZ NOT NULL,
    
    -- Revocation
    revoked_at TIMESTAMPTZ,
    revoked_reason VARCHAR(100),
    
    -- Device/session info
    user_agent TEXT,
    ip_address INET,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_refresh_tokens_token ON refresh_tokens(token_hash);
CREATE INDEX idx_refresh_tokens_user ON refresh_tokens(user_id);
CREATE INDEX idx_refresh_tokens_family ON refresh_tokens(family_id);
CREATE INDEX idx_refresh_tokens_expires ON refresh_tokens(expires_at);

-- ============================================
-- SESSIONS
-- ============================================
CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    session_id VARCHAR(255) NOT NULL UNIQUE,
    
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Session info
    user_agent TEXT,
    ip_address INET,
    
    -- Status
    is_active BOOLEAN DEFAULT true,
    
    -- Timestamps
    last_activity_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ended_at TIMESTAMPTZ
);

CREATE INDEX idx_sessions_session_id ON sessions(session_id);
CREATE INDEX idx_sessions_user ON sessions(user_id);
CREATE INDEX idx_sessions_expires ON sessions(expires_at);
CREATE INDEX idx_sessions_active ON sessions(is_active) WHERE is_active = true;

-- ============================================
-- JWT KEYS (for key rotation)
-- ============================================
CREATE TABLE jwt_keys (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Key identifier
    kid VARCHAR(100) NOT NULL,
    
    -- Key material (encrypted in production)
    algorithm VARCHAR(20) NOT NULL DEFAULT 'RS256',
    private_key TEXT NOT NULL,
    public_key TEXT NOT NULL,
    
    -- Key status
    is_active BOOLEAN DEFAULT true,
    is_current BOOLEAN DEFAULT false,
    
    -- Rotation
    expires_at TIMESTAMPTZ,
    rotated_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT unique_kid_per_tenant UNIQUE (tenant_id, kid)
);

CREATE INDEX idx_jwt_keys_tenant ON jwt_keys(tenant_id);
CREATE INDEX idx_jwt_keys_current ON jwt_keys(tenant_id, is_current) WHERE is_current = true;

-- ============================================
-- AUDIT LOG (immutable)
-- ============================================
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL,
    
    -- Actor
    actor_id UUID,
    actor_type VARCHAR(50) NOT NULL, -- 'user', 'client', 'system'
    actor_ip INET,
    actor_user_agent TEXT,
    
    -- Action
    action audit_action NOT NULL,
    resource_type VARCHAR(100) NOT NULL,
    resource_id UUID,
    
    -- Details
    description TEXT,
    old_value JSONB,
    new_value JSONB,
    metadata JSONB DEFAULT '{}',
    
    -- Timestamp (immutable)
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Partition by time for better performance
CREATE INDEX idx_audit_logs_tenant ON audit_logs(tenant_id);
CREATE INDEX idx_audit_logs_actor ON audit_logs(actor_id);
CREATE INDEX idx_audit_logs_resource ON audit_logs(resource_type, resource_id);
CREATE INDEX idx_audit_logs_action ON audit_logs(action);
CREATE INDEX idx_audit_logs_created ON audit_logs(created_at);

-- ============================================
-- ENTITY VERSION HISTORY
-- ============================================
CREATE TABLE entity_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL,
    
    entity_type VARCHAR(100) NOT NULL,
    entity_id UUID NOT NULL,
    version INTEGER NOT NULL,
    
    -- Snapshot
    data JSONB NOT NULL,
    
    -- Change info
    changed_by UUID,
    changed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    change_type VARCHAR(20) NOT NULL, -- 'create', 'update', 'delete'
    
    CONSTRAINT unique_entity_version UNIQUE (entity_type, entity_id, version)
);

CREATE INDEX idx_entity_history_entity ON entity_history(entity_type, entity_id);
CREATE INDEX idx_entity_history_version ON entity_history(entity_type, entity_id, version);

-- ============================================
-- PASSWORD RESET TOKENS
-- ============================================
CREATE TABLE password_reset_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_password_reset_tokens_token ON password_reset_tokens(token_hash);
CREATE INDEX idx_password_reset_tokens_user ON password_reset_tokens(user_id);

-- ============================================
-- EMAIL VERIFICATION TOKENS
-- ============================================
CREATE TABLE email_verification_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    email VARCHAR(255) NOT NULL,
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    
    expires_at TIMESTAMPTZ NOT NULL,
    verified_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_email_verification_tokens_token ON email_verification_tokens(token_hash);
CREATE INDEX idx_email_verification_tokens_user ON email_verification_tokens(user_id);

-- ============================================
-- FUNCTIONS & TRIGGERS
-- ============================================

-- Function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Apply updated_at trigger to all relevant tables
CREATE TRIGGER update_tenants_updated_at BEFORE UPDATE ON tenants FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_users_updated_at BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_roles_updated_at BEFORE UPDATE ON roles FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_permissions_updated_at BEFORE UPDATE ON permissions FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_groups_updated_at BEFORE UPDATE ON groups FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_oauth_clients_updated_at BEFORE UPDATE ON oauth_clients FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- Function to increment version
CREATE OR REPLACE FUNCTION increment_version()
RETURNS TRIGGER AS $$
BEGIN
    NEW.version = OLD.version + 1;
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Apply version increment trigger
CREATE TRIGGER increment_tenants_version BEFORE UPDATE ON tenants FOR EACH ROW EXECUTE FUNCTION increment_version();
CREATE TRIGGER increment_users_version BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION increment_version();
CREATE TRIGGER increment_roles_version BEFORE UPDATE ON roles FOR EACH ROW EXECUTE FUNCTION increment_version();
CREATE TRIGGER increment_permissions_version BEFORE UPDATE ON permissions FOR EACH ROW EXECUTE FUNCTION increment_version();
CREATE TRIGGER increment_groups_version BEFORE UPDATE ON groups FOR EACH ROW EXECUTE FUNCTION increment_version();
CREATE TRIGGER increment_oauth_clients_version BEFORE UPDATE ON oauth_clients FOR EACH ROW EXECUTE FUNCTION increment_version();

-- Function to save entity history on changes
CREATE OR REPLACE FUNCTION save_entity_history()
RETURNS TRIGGER AS $$
DECLARE
    change_type_val VARCHAR(20);
    entity_type_val VARCHAR(100);
    tenant_id_val UUID;
    changed_by_val UUID;
BEGIN
    entity_type_val = TG_TABLE_NAME;
    
    -- Determinar el tenant_id según la tabla
    IF TG_TABLE_NAME = 'tenants' THEN
        tenant_id_val = NEW.id;
    ELSIF TG_OP = 'INSERT' THEN
        tenant_id_val = COALESCE(
            (NEW.tenant_id)::UUID,
            '00000000-0000-0000-0000-000000000001'::UUID
        );
    ELSIF TG_OP = 'UPDATE' THEN
        tenant_id_val = COALESCE(
            (NEW.tenant_id)::UUID,
            '00000000-0000-0000-0000-000000000001'::UUID
        );
    END IF;
    
    IF TG_OP = 'INSERT' THEN
        change_type_val = 'create';
        changed_by_val = (NEW.created_by)::UUID;
        
        INSERT INTO entity_history (tenant_id, entity_type, entity_id, version, data, changed_by, change_type)
        VALUES (
            tenant_id_val,
            entity_type_val,
            NEW.id,
            COALESCE((NEW.version)::INTEGER, 1),
            to_jsonb(NEW),
            changed_by_val,
            change_type_val
        );
        RETURN NEW;
        
    ELSIF TG_OP = 'UPDATE' THEN
        change_type_val = CASE 
            WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete'
            ELSE 'update'
        END;
        changed_by_val = (NEW. updated_by)::UUID;
        
        INSERT INTO entity_history (tenant_id, entity_type, entity_id, version, data, changed_by, change_type)
        VALUES (
            tenant_id_val,
            entity_type_val,
            NEW.id,
            COALESCE((NEW.version)::INTEGER, 1),
            to_jsonb(NEW),
            changed_by_val,
            change_type_val
        );
        RETURN NEW;
    END IF;
    
    RETURN NULL;
END;
$$ language 'plpgsql';

-- Apply entity history trigger
CREATE TRIGGER save_tenants_history AFTER INSERT OR UPDATE ON tenants FOR EACH ROW EXECUTE FUNCTION save_entity_history();
CREATE TRIGGER save_users_history AFTER INSERT OR UPDATE ON users FOR EACH ROW EXECUTE FUNCTION save_entity_history();
CREATE TRIGGER save_roles_history AFTER INSERT OR UPDATE ON roles FOR EACH ROW EXECUTE FUNCTION save_entity_history();
CREATE TRIGGER save_permissions_history AFTER INSERT OR UPDATE ON permissions FOR EACH ROW EXECUTE FUNCTION save_entity_history();
CREATE TRIGGER save_groups_history AFTER INSERT OR UPDATE ON groups FOR EACH ROW EXECUTE FUNCTION save_entity_history();
CREATE TRIGGER save_oauth_clients_history AFTER INSERT OR UPDATE ON oauth_clients FOR EACH ROW EXECUTE FUNCTION save_entity_history();

-- ============================================
-- SEED DATA - Default tenant and admin
-- ============================================
-- Note: In production, these should be created via the API with proper secrets

-- Insert default/master tenant
INSERT INTO tenants (id, name, slug, display_name, description)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'master',
    'master',
    'Master Realm',
    'Default master realm for system administration'
);
