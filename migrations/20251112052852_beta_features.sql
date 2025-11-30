-- Beta stage features migration for Vaultara IAM
-- Includes: License system, Identity providers, Cross-domain sessions, MFA, WebAuthn, ABAC, SAML

-- ============================================
-- LICENSE SYSTEM
-- ============================================

CREATE TYPE license_tier AS ENUM ('free', 'starter', 'professional', 'enterprise', 'founder');
CREATE TYPE license_status AS ENUM ('active', 'expired', 'suspended', 'cancelled');

CREATE TABLE licenses (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- License info
    license_key VARCHAR(255) NOT NULL UNIQUE,
    tier license_tier NOT NULL DEFAULT 'free',
    status license_status NOT NULL DEFAULT 'active',
    
    -- Limits
    max_users INTEGER DEFAULT 10,
    max_groups INTEGER DEFAULT 5,
    max_oauth_clients INTEGER DEFAULT 3,
    max_identity_providers INTEGER DEFAULT 1,
    
    -- Features
    features JSONB DEFAULT '{"mfa": false, "sso": false, "saml": false, "webauthn": false, "audit_retention_days": 30, "custom_branding": false}',
    
    -- Validity
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    valid_from TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    valid_until TIMESTAMPTZ,
    
    -- Founder bypass
    is_founder BOOLEAN DEFAULT false,
    founder_secret_hash VARCHAR(255),
    
    -- Audit
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT unique_license_per_tenant UNIQUE (tenant_id)
);

CREATE INDEX idx_licenses_tenant ON licenses(tenant_id);
CREATE INDEX idx_licenses_key ON licenses(license_key);
CREATE INDEX idx_licenses_status ON licenses(status);

-- ============================================
-- IDENTITY PROVIDERS (OAuth, SAML, etc.)
-- ============================================

CREATE TYPE idp_type AS ENUM ('oauth2', 'oidc', 'saml', 'ldap');
CREATE TYPE idp_status AS ENUM ('active', 'inactive', 'testing');

CREATE TABLE identity_providers (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Provider info
    name VARCHAR(100) NOT NULL,
    display_name VARCHAR(255),
    description TEXT,
    provider_type idp_type NOT NULL,
    status idp_status NOT NULL DEFAULT 'inactive',
    
    -- Provider identification
    provider_id VARCHAR(100), -- e.g., 'google', 'facebook', 'github', 'custom'
    logo_url TEXT,
    
    -- OAuth2/OIDC configuration
    client_id VARCHAR(500),
    client_secret_encrypted TEXT, -- encrypted client secret
    authorization_url TEXT,
    token_url TEXT,
    userinfo_url TEXT,
    jwks_url TEXT,
    scopes TEXT[] DEFAULT '{openid, profile, email}',
    
    -- SAML configuration
    saml_entity_id TEXT,
    saml_sso_url TEXT,
    saml_slo_url TEXT,
    saml_certificate TEXT,
    saml_signing_certificate TEXT,
    saml_name_id_format VARCHAR(100) DEFAULT 'urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress',
    
    -- Attribute mapping
    attribute_mapping JSONB DEFAULT '{"email": "email", "name": "name", "given_name": "given_name", "family_name": "family_name"}',
    
    -- Settings
    auto_create_users BOOLEAN DEFAULT true,
    update_user_on_login BOOLEAN DEFAULT true,
    sync_groups BOOLEAN DEFAULT false,
    default_roles TEXT[] DEFAULT '{}',
    
    -- Priority (for login page ordering)
    priority INTEGER DEFAULT 0,
    
    -- Audit
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_idp_name_per_tenant UNIQUE (tenant_id, name)
);

CREATE INDEX idx_identity_providers_tenant ON identity_providers(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_identity_providers_type ON identity_providers(provider_type) WHERE deleted_at IS NULL;

-- Trigger for identity_providers
CREATE TRIGGER update_identity_providers_updated_at BEFORE UPDATE ON identity_providers FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER increment_identity_providers_version BEFORE UPDATE ON identity_providers FOR EACH ROW EXECUTE FUNCTION increment_version();

-- ============================================
-- GROUP LOGIN RESTRICTIONS
-- ============================================

CREATE TABLE group_login_restrictions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    group_id UUID NOT NULL REFERENCES groups(id),
    
    -- Allowed login methods
    allowed_provider_ids UUID[] DEFAULT '{}', -- empty = all providers allowed
    require_mfa BOOLEAN DEFAULT false,
    allowed_mfa_types mfa_type[] DEFAULT '{}', -- empty = all types allowed
    
    -- Additional restrictions
    allowed_ip_ranges TEXT[] DEFAULT '{}', -- CIDR notation
    allowed_time_ranges JSONB DEFAULT '[]', -- e.g., [{"day": "monday", "start": "09:00", "end": "17:00"}]
    
    -- Audit
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    
    CONSTRAINT unique_group_login_restriction UNIQUE (group_id)
);

CREATE INDEX idx_group_login_restrictions_tenant ON group_login_restrictions(tenant_id);
CREATE INDEX idx_group_login_restrictions_group ON group_login_restrictions(group_id);

-- ============================================
-- FEDERATED IDENTITIES (External IdP links)
-- ============================================

CREATE TABLE federated_identities (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    identity_provider_id UUID NOT NULL REFERENCES identity_providers(id),
    
    -- External identity
    external_id VARCHAR(500) NOT NULL, -- Subject ID from the external IdP
    external_username VARCHAR(255),
    external_email VARCHAR(255),
    
    -- Tokens (encrypted)
    access_token_encrypted TEXT,
    refresh_token_encrypted TEXT,
    token_expires_at TIMESTAMPTZ,
    
    -- Profile data
    profile_data JSONB DEFAULT '{}',
    
    -- Timestamps
    first_login_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_login_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT unique_federated_identity UNIQUE (tenant_id, identity_provider_id, external_id)
);

CREATE INDEX idx_federated_identities_user ON federated_identities(user_id);
CREATE INDEX idx_federated_identities_provider ON federated_identities(identity_provider_id);

-- ============================================
-- CROSS-DOMAIN SESSIONS
-- ============================================

-- Global sessions table for cross-domain sharing
CREATE TABLE global_sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    session_token_hash VARCHAR(255) NOT NULL UNIQUE,
    
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Session metadata
    user_agent TEXT,
    ip_address INET,
    device_info JSONB DEFAULT '{}',
    
    -- Cross-domain tracking
    allowed_domains TEXT[] DEFAULT '{}', -- domains that can use this session
    origin_domain VARCHAR(255), -- domain where session was created
    
    -- Status
    is_active BOOLEAN DEFAULT true,
    last_activity_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    
    -- MFA verification status
    mfa_verified BOOLEAN DEFAULT false,
    mfa_verified_at TIMESTAMPTZ,
    mfa_method mfa_type,
    
    -- Timestamps
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ended_at TIMESTAMPTZ
);

CREATE INDEX idx_global_sessions_token ON global_sessions(session_token_hash);
CREATE INDEX idx_global_sessions_user ON global_sessions(user_id);
CREATE INDEX idx_global_sessions_tenant ON global_sessions(tenant_id);
CREATE INDEX idx_global_sessions_expires ON global_sessions(expires_at) WHERE is_active = true;

-- Domain session tokens (one-time use for cross-domain auth)
CREATE TABLE domain_session_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    global_session_id UUID NOT NULL REFERENCES global_sessions(id),
    
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    target_domain VARCHAR(255) NOT NULL,
    
    -- Token validity
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_domain_session_tokens_token ON domain_session_tokens(token_hash);
CREATE INDEX idx_domain_session_tokens_expires ON domain_session_tokens(expires_at);

-- ============================================
-- WEBAUTHN / PASSKEYS
-- ============================================

CREATE TABLE webauthn_credentials (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Credential info
    credential_id BYTEA NOT NULL,
    credential_id_base64 VARCHAR(500) NOT NULL,
    public_key BYTEA NOT NULL,
    public_key_algorithm INTEGER NOT NULL,
    
    -- Counter for replay attack prevention
    counter INTEGER NOT NULL DEFAULT 0,
    
    -- Device info
    device_name VARCHAR(255),
    device_type VARCHAR(50), -- 'platform', 'cross-platform'
    transports TEXT[], -- 'usb', 'nfc', 'ble', 'internal'
    
    -- Attestation
    aaguid BYTEA,
    attestation_format VARCHAR(50),
    
    -- Status
    is_active BOOLEAN DEFAULT true,
    last_used_at TIMESTAMPTZ,
    
    -- Timestamps
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT unique_webauthn_credential UNIQUE (tenant_id, credential_id_base64)
);

CREATE INDEX idx_webauthn_credentials_user ON webauthn_credentials(user_id);
CREATE INDEX idx_webauthn_credentials_tenant ON webauthn_credentials(tenant_id);

-- WebAuthn challenges (temporary storage for registration/authentication)
CREATE TABLE webauthn_challenges (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID REFERENCES users(id), -- nullable for registration
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    challenge BYTEA NOT NULL,
    challenge_type VARCHAR(20) NOT NULL, -- 'registration', 'authentication'
    
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_webauthn_challenges_expires ON webauthn_challenges(expires_at);

-- ============================================
-- TOTP MFA
-- ============================================

CREATE TABLE totp_secrets (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Secret (encrypted)
    secret_encrypted TEXT NOT NULL,
    
    -- Settings
    algorithm VARCHAR(10) DEFAULT 'SHA1', -- SHA1, SHA256, SHA512
    digits INTEGER DEFAULT 6,
    period INTEGER DEFAULT 30, -- seconds
    
    -- Backup codes (hashed)
    backup_codes_hashed TEXT[] DEFAULT '{}',
    backup_codes_used INTEGER DEFAULT 0,
    
    -- Status
    is_verified BOOLEAN DEFAULT false,
    verified_at TIMESTAMPTZ,
    is_active BOOLEAN DEFAULT true,
    
    -- Timestamps
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    
    CONSTRAINT unique_totp_per_user UNIQUE (user_id)
);

CREATE INDEX idx_totp_secrets_user ON totp_secrets(user_id);

-- ============================================
-- EMAIL VERIFICATION (extended)
-- ============================================

-- Add additional fields to existing email_verification_tokens if needed
ALTER TABLE email_verification_tokens ADD COLUMN IF NOT EXISTS verification_type VARCHAR(50) DEFAULT 'email_verification';
ALTER TABLE email_verification_tokens ADD COLUMN IF NOT EXISTS metadata JSONB DEFAULT '{}';

-- ============================================
-- PASSWORD RESET (extended)
-- ============================================

-- Add additional fields to existing password_reset_tokens if needed
ALTER TABLE password_reset_tokens ADD COLUMN IF NOT EXISTS ip_address INET;
ALTER TABLE password_reset_tokens ADD COLUMN IF NOT EXISTS user_agent TEXT;
ALTER TABLE password_reset_tokens ADD COLUMN IF NOT EXISTS metadata JSONB DEFAULT '{}';

-- ============================================
-- ABAC POLICIES (Rego-like)
-- ============================================

CREATE TYPE policy_effect AS ENUM ('allow', 'deny');
CREATE TYPE policy_status AS ENUM ('active', 'inactive', 'testing');

CREATE TABLE abac_policies (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    
    -- Policy info
    name VARCHAR(100) NOT NULL,
    display_name VARCHAR(255),
    description TEXT,
    
    -- Policy definition
    effect policy_effect NOT NULL DEFAULT 'allow',
    priority INTEGER NOT NULL DEFAULT 0, -- higher = evaluated first
    
    -- Resource matching
    resource_pattern VARCHAR(255) NOT NULL, -- e.g., 'users:*', 'groups:admin/*'
    actions TEXT[] NOT NULL DEFAULT '{}', -- e.g., ['read', 'write', 'delete']
    
    -- Conditions (Rego-like syntax stored as JSON)
    conditions JSONB NOT NULL DEFAULT '{}',
    -- Example: {
    --   "subject.role": {"in": ["admin", "manager"]},
    --   "resource.owner": {"equals": "subject.id"},
    --   "context.time": {"between": ["09:00", "17:00"]},
    --   "context.ip": {"in_cidr": ["10.0.0.0/8"]}
    -- }
    
    -- Status
    status policy_status NOT NULL DEFAULT 'active',
    
    -- Audit
    version INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    created_by UUID,
    updated_by UUID,
    
    CONSTRAINT unique_policy_name_per_tenant UNIQUE (tenant_id, name)
);

CREATE INDEX idx_abac_policies_tenant ON abac_policies(tenant_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_abac_policies_resource ON abac_policies(resource_pattern) WHERE deleted_at IS NULL;
CREATE INDEX idx_abac_policies_status ON abac_policies(status) WHERE deleted_at IS NULL;

-- Triggers
CREATE TRIGGER update_abac_policies_updated_at BEFORE UPDATE ON abac_policies FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER increment_abac_policies_version BEFORE UPDATE ON abac_policies FOR EACH ROW EXECUTE FUNCTION increment_version();

-- ============================================
-- SETUP STATUS
-- ============================================

CREATE TABLE system_settings (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    
    -- Setup status
    is_setup_complete BOOLEAN DEFAULT false,
    setup_completed_at TIMESTAMPTZ,
    setup_completed_by UUID,
    
    -- Installation info
    installation_id UUID DEFAULT uuid_generate_v4(),
    installed_at TIMESTAMPTZ DEFAULT NOW(),
    installed_version VARCHAR(50) DEFAULT '0.1.0',
    
    -- Current version
    current_version VARCHAR(50) DEFAULT '0.1.0',
    last_updated_at TIMESTAMPTZ DEFAULT NOW(),
    
    -- Founder access
    founder_secret_hash VARCHAR(255),
    founder_enabled BOOLEAN DEFAULT true,
    
    -- Settings
    settings JSONB DEFAULT '{}',
    
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Only one row allowed
CREATE UNIQUE INDEX idx_system_settings_singleton ON system_settings ((true));

-- Insert initial system settings
INSERT INTO system_settings (id, is_setup_complete, settings)
VALUES (
    '00000000-0000-0000-0000-000000000000',
    false,
    '{
        "allow_registration": false,
        "require_email_verification": true,
        "default_license_tier": "free",
        "session_lifetime_hours": 24,
        "global_session_lifetime_hours": 168
    }'
);

-- ============================================
-- AUDIT LOG EXTENSIONS
-- ============================================

-- Add new audit actions
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'mfa_challenge';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'webauthn_register';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'webauthn_authenticate';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'password_reset_request';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'password_reset_complete';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'email_verify';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'idp_login';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'session_share';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'policy_evaluate';
ALTER TYPE audit_action ADD VALUE IF NOT EXISTS 'license_update';

-- ============================================
-- REMOVE DEFAULT MASTER TENANT (for setup flow)
-- ============================================

-- Mark the default master tenant as needing setup
UPDATE tenants 
SET settings = settings || '{"needs_setup": true}'::jsonb 
WHERE id = '00000000-0000-0000-0000-000000000001';
