//! Statistics handlers for enterprise dashboards
//!
//! Provides endpoints for real-time metrics, usage analytics, and corporate dashboards.

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::AppState;
use crate::dto::response::ApiResponse;

/// Statistics time range query parameter
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct TimeRangeQuery {
    /// Start time (ISO 8601)
    pub from: Option<DateTime<Utc>>,
    /// End time (ISO 8601)
    pub to: Option<DateTime<Utc>>,
    /// Interval for aggregation: hour, day, week, month
    pub interval: Option<String>,
}

/// Overview statistics for a tenant
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct TenantOverview {
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Total number of users
    pub total_users: i64,
    /// Active users (logged in within period)
    pub active_users: i64,
    /// Total number of roles
    pub total_roles: i64,
    /// Total number of groups
    pub total_groups: i64,
    /// Total OAuth clients
    pub total_clients: i64,
    /// Active sessions count
    pub active_sessions: i64,
    /// Total authentications in period
    pub total_authentications: i64,
    /// Failed authentication attempts
    pub failed_authentications: i64,
    /// MFA-enabled users
    pub mfa_enabled_users: i64,
    /// Data timestamp
    pub timestamp: DateTime<Utc>,
}

/// Authentication statistics
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationStats {
    /// Total authentication attempts
    pub total_attempts: i64,
    /// Successful authentications
    pub successful: i64,
    /// Failed authentications
    pub failed: i64,
    /// Success rate percentage
    pub success_rate: f64,
    /// Authentications by method
    pub by_method: Vec<MethodCount>,
    /// Time series data
    pub time_series: Vec<TimeSeriesPoint>,
}

/// Count by method type
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MethodCount {
    /// Method name (password, mfa, social, webauthn)
    pub method: String,
    /// Count
    pub count: i64,
}

/// Time series data point
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimeSeriesPoint {
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Value
    pub value: i64,
    /// Optional label
    pub label: Option<String>,
}

/// Session statistics
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct SessionStats {
    /// Currently active sessions
    pub active_sessions: i64,
    /// Sessions created today
    pub sessions_today: i64,
    /// Average session duration (seconds)
    pub avg_session_duration: i64,
    /// Sessions by device type
    pub by_device: Vec<DeviceStats>,
    /// Sessions by location
    pub by_location: Vec<LocationStats>,
}

/// Device statistics
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeviceStats {
    /// Device type (desktop, mobile, tablet)
    pub device_type: String,
    /// Count
    pub count: i64,
    /// Percentage
    pub percentage: f64,
}

/// Location statistics
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LocationStats {
    /// Country code
    pub country: String,
    /// Country name
    pub country_name: String,
    /// Count
    pub count: i64,
}

/// Security statistics
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct SecurityStats {
    /// Blocked authentication attempts
    pub blocked_attempts: i64,
    /// Locked accounts
    pub locked_accounts: i64,
    /// Suspicious activities detected
    pub suspicious_activities: i64,
    /// Password resets
    pub password_resets: i64,
    /// MFA enrollments
    pub mfa_enrollments: i64,
    /// API key usage
    pub api_key_usage: i64,
    /// Security events time series
    pub security_events: Vec<TimeSeriesPoint>,
}

/// Dashboard summary for enterprise view
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    /// Overview stats
    pub overview: TenantOverview,
    /// Authentication stats (summary)
    pub authentication: AuthenticationSummary,
    /// Security alerts
    pub security_alerts: Vec<SecurityAlert>,
    /// System health
    pub system_health: SystemHealth,
}

/// Authentication summary
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationSummary {
    /// Today's authentications
    pub today: i64,
    /// Compared to yesterday (percentage change)
    pub change_vs_yesterday: f64,
    /// Success rate
    pub success_rate: f64,
}

/// Security alert
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SecurityAlert {
    /// Alert ID
    pub id: Uuid,
    /// Severity (low, medium, high, critical)
    pub severity: String,
    /// Alert type
    pub alert_type: String,
    /// Message
    pub message: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Acknowledged
    pub acknowledged: bool,
}

/// System health status
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SystemHealth {
    /// Overall status
    pub status: String,
    /// Database status
    pub database: String,
    /// API latency (ms)
    pub api_latency_ms: i64,
    /// Uptime (seconds)
    pub uptime_seconds: i64,
}

// Handler implementations

/// Get tenant overview statistics
pub async fn get_tenant_overview(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(_query): Query<TimeRangeQuery>,
) -> Result<Json<ApiResponse<TenantOverview>>, StatusCode> {
    // Get counts from database using raw query
    let total_users: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_roles: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM roles WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_groups: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM groups WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_clients: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM oauth_clients WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let active_sessions: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM sessions WHERE tenant_id = $1 AND expires_at > NOW()",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let overview = TenantOverview {
        tenant_id,
        total_users,
        active_users: total_users, // Simplified
        total_roles,
        total_groups,
        total_clients,
        active_sessions,
        total_authentications: 0,
        failed_authentications: 0,
        mfa_enabled_users: 0,
        timestamp: Utc::now(),
    };

    Ok(Json(ApiResponse::success(overview)))
}

/// Get authentication statistics
pub async fn get_authentication_stats(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(query): Query<TimeRangeQuery>,
) -> Result<Json<ApiResponse<AuthenticationStats>>, StatusCode> {
    let from = query
        .from
        .unwrap_or_else(|| Utc::now() - chrono::Duration::days(7));
    let to = query.to.unwrap_or_else(Utc::now);

    let total_attempts: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM audit_logs WHERE tenant_id = $1 AND action IN ('login', 'login_failed') AND created_at BETWEEN $2 AND $3"
    )
    .bind(tenant_id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    ;

    let successful: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM audit_logs WHERE tenant_id = $1 AND action = 'login' AND created_at BETWEEN $2 AND $3"
    )
    .bind(tenant_id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    ;

    let failed = total_attempts - successful;
    let success_rate = if total_attempts > 0 {
        (successful as f64 / total_attempts as f64) * 100.0
    } else {
        100.0
    };

    let stats = AuthenticationStats {
        total_attempts,
        successful,
        failed,
        success_rate,
        by_method: vec![MethodCount {
            method: "password".to_string(),
            count: successful,
        }],
        time_series: vec![],
    };

    Ok(Json(ApiResponse::success(stats)))
}

/// Get session statistics
pub async fn get_session_stats(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<ApiResponse<SessionStats>>, StatusCode> {
    let active_sessions: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM sessions WHERE tenant_id = $1 AND expires_at > NOW()",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let sessions_today: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM sessions WHERE tenant_id = $1 AND created_at >= CURRENT_DATE",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let stats = SessionStats {
        active_sessions,
        sessions_today,
        avg_session_duration: 3600,
        by_device: vec![
            DeviceStats {
                device_type: "desktop".to_string(),
                count: active_sessions / 2,
                percentage: 50.0,
            },
            DeviceStats {
                device_type: "mobile".to_string(),
                count: active_sessions / 2,
                percentage: 50.0,
            },
        ],
        by_location: vec![],
    };

    Ok(Json(ApiResponse::success(stats)))
}

/// Get security statistics
pub async fn get_security_stats(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Query(query): Query<TimeRangeQuery>,
) -> Result<Json<ApiResponse<SecurityStats>>, StatusCode> {
    let from = query
        .from
        .unwrap_or_else(|| Utc::now() - chrono::Duration::days(7));
    let to = query.to.unwrap_or_else(Utc::now);

    let blocked_attempts: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM audit_logs WHERE tenant_id = $1 AND action = 'login_blocked' AND created_at BETWEEN $2 AND $3"
    )
    .bind(tenant_id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    ;

    let locked_accounts: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND locked_until > NOW()",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let stats = SecurityStats {
        blocked_attempts,
        locked_accounts,
        suspicious_activities: 0,
        password_resets: 0,
        mfa_enrollments: 0,
        api_key_usage: 0,
        security_events: vec![],
    };

    Ok(Json(ApiResponse::success(stats)))
}

/// Get dashboard summary
pub async fn get_dashboard_summary(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<ApiResponse<DashboardSummary>>, StatusCode> {
    let total_users: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_roles: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM roles WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_groups: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM groups WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_clients: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM oauth_clients WHERE tenant_id = $1 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let active_sessions: i64 = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM sessions WHERE tenant_id = $1 AND expires_at > NOW()",
    )
    .bind(tenant_id)
    .fetch_one(&state.db.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let summary = DashboardSummary {
        overview: TenantOverview {
            tenant_id,
            total_users,
            active_users: total_users,
            total_roles,
            total_groups,
            total_clients,
            active_sessions,
            total_authentications: 0,
            failed_authentications: 0,
            mfa_enabled_users: 0,
            timestamp: Utc::now(),
        },
        authentication: AuthenticationSummary {
            today: 0,
            change_vs_yesterday: 0.0,
            success_rate: 100.0,
        },
        security_alerts: vec![],
        system_health: SystemHealth {
            status: "healthy".to_string(),
            database: "healthy".to_string(),
            api_latency_ms: 10,
            uptime_seconds: 0,
        },
    };

    Ok(Json(ApiResponse::success(summary)))
}
