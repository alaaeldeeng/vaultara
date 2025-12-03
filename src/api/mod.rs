//! API module - HTTP handlers and routing

pub mod extractors;
pub mod handlers;
pub mod middleware;

use std::{sync::Arc, time::Duration};

use aide::{
    axum::{
        ApiRouter, IntoApiResponse,
        routing::{delete, get, post},
    },
    openapi::{Info, OpenApi},
    swagger::Swagger,
};
use axum::{
    Extension, Json, Router,
    http::{Method, header},
};
use http::StatusCode;
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::infrastructure::{config::Config, database::Database};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: Config,
}

/// Creates the main application router with all routes configured
pub fn create_router(db: Database, config: Config) -> Router {
    let state = AppState { db, config };

    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .max_age(Duration::from_secs(3600));

    let mut api = OpenApi {
        info: Info {
            description: Some("an example API".to_string()),
            ..Info::default()
        },
        ..OpenApi::default()
    };

    // Build the router
    ApiRouter::new()
        // Health check endpoints
        .api_route("/health", get(handlers::health::health_check))
        .api_route("/ready", get(handlers::health::readiness_check))
        .api_route("/live", get(handlers::health::liveness_check))
        .api_route(
            "/health/detailed",
            get(handlers::health::detailed_health_check),
        )
        // Metrics endpoint (Prometheus-compatible)
        .api_route("/metrics", get(handlers::health::metrics))
        // Setup endpoints (no auth required)
        .api_route("/setup/status", get(handlers::setup::get_setup_status))
        .api_route("/setup/check", get(handlers::setup::requires_setup))
        .api_route("/setup", post(handlers::setup::perform_setup))
        // OIDC Discovery endpoints
        .api_route(
            "/.well-known/openid-configuration",
            get(handlers::oidc::openid_configuration),
        )
        .api_route("/.well-known/jwks.json", get(handlers::oidc::jwks))
        // OAuth2/OIDC endpoints
        .api_route("/oauth/authorize", get(handlers::oauth::authorize))
        .api_route("/oauth/token", post(handlers::oauth::token))
        .api_route("/oauth/revoke", post(handlers::oauth::revoke))
        .api_route("/oauth/introspect", post(handlers::oauth::introspect))
        .api_route("/oauth/userinfo", get(handlers::oauth::userinfo))
        // API v1 routes
        .merge(api_v1_router())
        .finish_api(&mut api)
        .layer(Extension(Arc::new(api)))
        // Add middleware
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(PropagateRequestIdLayer::x_request_id())
        // Add state
        .with_state(state)
}

async fn serve_openapi(Extension(api): Extension<Arc<OpenApi>>) -> impl IntoApiResponse {
    Json(api)
}

/// API v1 routes
fn api_v1_router() -> ApiRouter<AppState> {
    ApiRouter::new()
        // API Documentation
        .api_route(
            "/api/v1/docs",
            get(Swagger::new("/api/v1/docs/openapi.json")
                .with_title("Vaultara API Docs")
                .axum_handler()),
        )
        .route("/api/v1/docs/openapi.json", get(serve_openapi))
        // Tenants/Realms
        .api_route(
            "/api/v1/tenants",
            get(handlers::tenants::list_tenants).post(handlers::tenants::create_tenant),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}",
            get(handlers::tenants::get_tenant)
                .put(handlers::tenants::update_tenant)
                .delete(handlers::tenants::delete_tenant),
        )
        // Licenses
        .api_route(
            "/api/v1/tenants/{tenant_id}/license",
            get(handlers::licenses::get_license).post(handlers::licenses::create_license),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/license/limits/{resource}",
            get(handlers::licenses::check_license_limit),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/license/features/{feature}",
            get(handlers::licenses::check_feature),
        )
        .api_route(
            "/api/v1/admin/licenses/generate",
            post(handlers::licenses::generate_license_key),
        )
        // Users
        .api_route(
            "/api/v1/tenants/{tenant_id}/users",
            get(handlers::users::list_users).post(handlers::users::create_user),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}",
            get(handlers::users::get_user)
                .put(handlers::users::update_user)
                .delete(handlers::users::delete_user),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/roles",
            get(handlers::users::get_user_roles).post(handlers::users::assign_role),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/roles/{role_id}",
            delete(handlers::users::remove_role),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/groups",
            get(handlers::users::get_user_groups).post(handlers::users::assign_group),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/groups/{group_id}",
            delete(handlers::users::remove_group),
        )
        // Roles
        .api_route(
            "/api/v1/tenants/{tenant_id}/roles",
            get(handlers::roles::list_roles).post(handlers::roles::create_role),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/roles/{role_id}",
            get(handlers::roles::get_role)
                .put(handlers::roles::update_role)
                .delete(handlers::roles::delete_role),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/roles/{role_id}/permissions",
            get(handlers::roles::get_role_permissions).post(handlers::roles::assign_permission),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/roles/{role_id}/permissions/{permission_id}",
            delete(handlers::roles::remove_permission),
        )
        // Permissions
        .api_route(
            "/api/v1/tenants/{tenant_id}/permissions",
            get(handlers::permissions::list_permissions)
                .post(handlers::permissions::create_permission),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/permissions/{permission_id}",
            get(handlers::permissions::get_permission)
                .put(handlers::permissions::update_permission)
                .delete(handlers::permissions::delete_permission),
        )
        // Groups
        .api_route(
            "/api/v1/tenants/{tenant_id}/groups",
            get(handlers::groups::list_groups).post(handlers::groups::create_group),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/groups/{group_id}",
            get(handlers::groups::get_group)
                .put(handlers::groups::update_group)
                .delete(handlers::groups::delete_group),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/groups/{group_id}/members",
            get(handlers::groups::get_group_members),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/groups/{group_id}/roles",
            get(handlers::groups::get_group_roles).post(handlers::groups::assign_role),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/groups/{group_id}/roles/{role_id}",
            delete(handlers::groups::remove_role),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/groups/{group_id}/login-providers",
            get(handlers::identity_providers::get_group_login_providers),
        )
        // OAuth Clients
        .api_route(
            "/api/v1/tenants/{tenant_id}/clients",
            get(handlers::clients::list_clients).post(handlers::clients::create_client),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/clients/{client_id}",
            get(handlers::clients::get_client)
                .put(handlers::clients::update_client)
                .delete(handlers::clients::delete_client),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/clients/{client_id}/secret",
            post(handlers::clients::regenerate_secret),
        )
        // Identity Providers
        .api_route(
            "/api/v1/tenants/{tenant_id}/identity-providers",
            get(handlers::identity_providers::list_identity_providers)
                .post(handlers::identity_providers::create_identity_provider),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/identity-providers/{provider_id}",
            get(handlers::identity_providers::get_identity_provider),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/identity-providers/login",
            get(handlers::identity_providers::get_login_providers),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/identity-providers/{provider_id}/authorize",
            get(handlers::identity_providers::get_authorization_url),
        )
        // Sessions
        .api_route(
            "/api/v1/tenants/{tenant_id}/sessions",
            get(handlers::sessions::list_sessions),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/sessions/{session_id}",
            delete(handlers::sessions::revoke_session),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/sessions",
            get(handlers::sessions::get_user_sessions)
                .delete(handlers::sessions::revoke_user_sessions),
        )
        // Global Sessions (cross-domain)
        .api_route(
            "/api/v1/sessions/global",
            post(handlers::global_sessions::create_global_session),
        )
        .api_route(
            "/api/v1/sessions/global/{session_token}",
            get(handlers::global_sessions::validate_global_session)
                .delete(handlers::global_sessions::end_global_session),
        )
        .api_route(
            "/api/v1/sessions/global/{session_token}/transfer",
            post(handlers::global_sessions::create_domain_transfer),
        )
        .api_route(
            "/api/v1/sessions/transfer/redeem",
            post(handlers::global_sessions::redeem_domain_transfer),
        )
        .api_route(
            "/api/v1/sessions/global/me",
            get(handlers::global_sessions::get_user_global_sessions),
        )
        .api_route(
            "/api/v1/sessions/global/me/all",
            delete(handlers::global_sessions::end_all_global_sessions),
        )
        // MFA - TOTP
        .api_route("/api/v1/mfa/totp/setup", post(handlers::mfa::setup_totp))
        .api_route(
            "/api/v1/mfa/totp/verify",
            post(handlers::mfa::verify_totp_setup),
        )
        .api_route(
            "/api/v1/mfa/totp/{user_id}/verify",
            post(handlers::mfa::verify_totp),
        )
        .api_route(
            "/api/v1/mfa/totp/disable",
            delete(handlers::mfa::disable_totp),
        )
        // MFA - WebAuthn
        .api_route(
            "/api/v1/mfa/webauthn/credentials",
            get(handlers::mfa::get_webauthn_credentials),
        )
        .api_route(
            "/api/v1/mfa/webauthn/register/begin",
            post(handlers::mfa::begin_webauthn_registration),
        )
        .api_route(
            "/api/v1/mfa/webauthn/credentials/{credential_id}",
            delete(handlers::mfa::delete_webauthn_credential),
        )
        // Password Reset
        .api_route(
            "/api/v1/tenants/{tenant_id}/auth/password-reset",
            post(handlers::auth::request_password_reset),
        )
        .api_route(
            "/api/v1/auth/password-reset/{token}/validate",
            get(handlers::auth::validate_reset_token),
        )
        .api_route(
            "/api/v1/auth/password-reset/complete",
            post(handlers::auth::complete_password_reset),
        )
        // Email Verification
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/verify-email",
            post(handlers::auth::resend_verification_email),
        )
        .api_route(
            "/api/v1/auth/verify-email",
            post(handlers::auth::verify_email),
        )
        // ABAC Policies
        .api_route(
            "/api/v1/tenants/{tenant_id}/policies",
            get(handlers::policies::list_policies).post(handlers::policies::create_policy),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/policies/{policy_id}",
            get(handlers::policies::get_policy),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/policies/evaluate",
            post(handlers::policies::evaluate_policies),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/users/{user_id}/check-access",
            get(handlers::policies::quick_check),
        )
        // Audit logs
        .api_route(
            "/api/v1/tenants/{tenant_id}/audit-logs",
            get(handlers::audit::list_audit_logs),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/audit-logs/{log_id}",
            get(handlers::audit::get_audit_log),
        )
        // Keys
        .api_route(
            "/api/v1/tenants/{tenant_id}/keys",
            get(handlers::keys::list_keys),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/keys/rotate",
            post(handlers::keys::rotate_keys),
        )
        // Integration endpoints for external services
        .api_route(
            "/api/v1/integration/validate",
            post(handlers::integration::validate_token),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/integration/check-permission",
            post(handlers::integration::check_permission),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/integration/check-permissions",
            post(handlers::integration::batch_check_permissions),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/integration/users/{user_id}",
            get(handlers::integration::get_integration_user),
        )
        .api_route(
            "/api/v1/integration/session/validate",
            get(handlers::integration::validate_session),
        )
        // Kubernetes integration endpoints
        .api_route("/api/v1/k8s/health", get(handlers::kubernetes::k8s_health))
        .api_route(
            "/api/v1/k8s/tokenreview",
            post(handlers::kubernetes::token_review),
        )
        .api_route(
            "/api/v1/k8s/authorize",
            post(handlers::kubernetes::subject_access_review),
        )
        // Statistics endpoints for dashboards
        .api_route(
            "/api/v1/tenants/{tenant_id}/stats/overview",
            get(handlers::statistics::get_tenant_overview),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/stats/auth",
            get(handlers::statistics::get_authentication_stats),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/stats/sessions",
            get(handlers::statistics::get_session_stats),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/stats/security",
            get(handlers::statistics::get_security_stats),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/stats/dashboard",
            get(handlers::statistics::get_dashboard_summary),
        )
        // Plugin management endpoints (admin)
        .api_route(
            "/api/v1/plugins",
            get(handlers::plugins::list_plugins).post(handlers::plugins::install_plugin),
        )
        .api_route(
            "/api/v1/plugins/{plugin_id}",
            get(handlers::plugins::get_plugin).delete(handlers::plugins::uninstall_plugin),
        )
        .api_route(
            "/api/v1/plugins/{plugin_id}/status",
            post(handlers::plugins::update_plugin_status),
        )
        .api_route(
            "/api/v1/plugins/{plugin_id}/config-schema",
            get(handlers::plugins::get_plugin_config_schema),
        )
        .api_route(
            "/api/v1/plugins/{plugin_id}/health",
            get(handlers::plugins::plugin_health_check),
        )
        // Tenant plugin management
        .api_route(
            "/api/v1/tenants/{tenant_id}/plugins",
            get(handlers::plugins::list_tenant_plugins),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/plugins/{plugin_id}",
            get(handlers::plugins::get_tenant_plugin)
                .post(handlers::plugins::install_tenant_plugin)
                .delete(handlers::plugins::uninstall_tenant_plugin),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/plugins/{plugin_id}/config",
            post(handlers::plugins::update_tenant_plugin_config),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/plugins/{plugin_id}/status",
            post(handlers::plugins::set_tenant_plugin_status),
        )
        .api_route(
            "/api/v1/tenants/{tenant_id}/plugins/{plugin_id}/config-schema",
            get(handlers::plugins::get_tenant_plugin_config_schema),
        )
}
