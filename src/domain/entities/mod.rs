//! Domain entities

mod abac_policy;
mod api_key;
mod audit_log;
mod email_template;
mod global_session;
mod group;
mod identity_provider;
mod jwt_key;
mod kubernetes;
mod ldap;
mod license;
mod oauth_client;
mod permission;
mod plugin;
mod role;
mod security_config;
mod session;
mod system_settings;
mod tenant;
mod totp;
mod user;
mod webauthn;
mod webhook;

pub use abac_policy::{
    AbacPolicy, Condition, ConditionOperator, EnvironmentContext, MatchedPolicy, PolicyContext,
    PolicyEffect, PolicyEvaluationResult, PolicyStatus, ResourceContext, SubjectContext,
};
pub use api_key::{ApiKey, ApiKeyWithSecret};
pub use audit_log::AuditLog;
pub use email_template::{DefaultTemplates, EmailTemplate, RenderedEmail, template_types};
pub use global_session::{DomainSessionToken, GlobalSession, SessionValidation};
pub use group::Group;
pub use identity_provider::{
    AttributeMapping, FederatedIdentity, GroupLoginRestriction, IdentityProvider, IdpStatus,
    IdpType,
};
pub use jwt_key::JwtKey;
pub use kubernetes::{
    NonResourceAttributes, ResourceAttributes, ServiceAccount, SubjectAccessReviewRequest,
    SubjectAccessReviewResponse, SubjectAccessReviewSpec, SubjectAccessReviewStatus,
    TokenReviewRequest, TokenReviewResponse, TokenReviewSpec, TokenReviewStatus, TokenReviewUser,
};
pub use ldap::{LdapConfig, LdapGroup, LdapSyncResult, LdapSyncStatus, LdapUser};
pub use license::{License, LicenseFeatures, LicenseStatus, LicenseTier};
pub use oauth_client::OAuthClient;
pub use permission::Permission;
pub use plugin::{
    Plugin, PluginEvent, PluginHookContext, PluginHookResult, PluginInstance, PluginManifest,
    PluginRuntime, PluginStatus, PluginType, hooks,
};
pub use role::Role;
pub use security_config::TenantSecurityConfig;
pub use session::Session;
pub use system_settings::{
    SetupRequest, SetupResponse, SetupStatusResponse, SystemSettings, SystemSettingsConfig,
};
pub use tenant::Tenant;
pub use totp::{TotpSecret, TotpSetupResponse, TotpVerifyRequest, TotpVerifyResult};
pub use user::{MfaType, User, UserStatus};
pub use webauthn::{
    AuthenticatorSelection, CredentialDescriptor, PubKeyCredParam, RelyingParty,
    WebAuthnAuthenticationOptions, WebAuthnChallenge, WebAuthnCredential,
    WebAuthnRegistrationOptions, WebAuthnUser,
};
pub use webhook::{
    Webhook, WebhookActor, WebhookDelivery, WebhookEventPayload, WebhookStatus, events,
};
