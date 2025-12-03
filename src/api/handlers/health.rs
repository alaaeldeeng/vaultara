//! Health check and metrics handlers

use std::sync::OnceLock;
use std::time::Instant;

use aide::axum::IntoApiResponse;
use axum::response::IntoResponse;
use axum::{Json, extract::State, http::StatusCode};
use schemars::JsonSchema;
use serde::Serialize;

use crate::api::AppState;

/// Server start time for uptime calculation
static START_TIME: OnceLock<Instant> = OnceLock::new();

/// Initialize the server start time. Call this at server startup.
pub fn init_start_time() {
    START_TIME.get_or_init(Instant::now);
}

fn get_uptime_seconds() -> u64 {
    START_TIME.get_or_init(Instant::now).elapsed().as_secs()
}

/// Basic health check response
#[derive(Serialize, JsonSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

/// Detailed readiness check response
#[derive(Serialize, JsonSchema)]
pub struct ReadinessResponse {
    pub status: String,
    pub database: String,
    pub latency_ms: Option<u64>,
}

/// Liveness check response (for Kubernetes)
#[derive(Serialize, JsonSchema)]
pub struct LivenessResponse {
    pub status: String,
    pub uptime_seconds: u64,
}

/// Detailed health check response with all components
#[derive(Serialize, JsonSchema)]
pub struct DetailedHealthResponse {
    pub status: String,
    pub version: String,
    pub components: HealthComponents,
    pub info: HealthInfo,
}

#[derive(Serialize, JsonSchema)]
pub struct HealthComponents {
    pub database: ComponentHealth,
    pub email: ComponentHealth,
}

#[derive(Serialize, JsonSchema)]
pub struct ComponentHealth {
    pub status: String,
    pub latency_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

#[derive(Serialize, JsonSchema)]
pub struct HealthInfo {
    pub server_time: String,
    pub environment: String,
}

/// Simple health check endpoint - always returns OK if server is running
pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Readiness check endpoint - checks database connectivity
pub async fn readiness_check(State(state): State<AppState>) -> impl IntoApiResponse {
    let start = Instant::now();

    // Check database connection
    match state.db.health_check().await {
        Ok(_) => {
            let latency = start.elapsed().as_millis() as u64;
            Json(ReadinessResponse {
                status: "ready".to_string(),
                database: "connected".to_string(),
                latency_ms: Some(latency),
            })
            .into_response()
        }
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// Liveness check endpoint - for Kubernetes liveness probes
pub async fn liveness_check() -> Json<LivenessResponse> {
    Json(LivenessResponse {
        status: "alive".to_string(),
        uptime_seconds: get_uptime_seconds(),
    })
}

/// Detailed health check - checks all components
pub async fn detailed_health_check(State(state): State<AppState>) -> Json<DetailedHealthResponse> {
    // Check database
    let db_start = Instant::now();
    let db_health = match state.db.health_check().await {
        Ok(_) => ComponentHealth {
            status: "healthy".to_string(),
            latency_ms: Some(db_start.elapsed().as_millis() as u64),
            details: None,
        },
        Err(e) => ComponentHealth {
            status: "unhealthy".to_string(),
            latency_ms: Some(db_start.elapsed().as_millis() as u64),
            details: Some(e.to_string()),
        },
    };

    // Email service check (just config validation)
    let email_health = if state.config.email.enabled {
        ComponentHealth {
            status: "configured".to_string(),
            latency_ms: None,
            details: Some(format!(
                "smtp: {}:{}",
                state.config.email.smtp_host, state.config.email.smtp_port
            )),
        }
    } else {
        ComponentHealth {
            status: "disabled".to_string(),
            latency_ms: None,
            details: None,
        }
    };

    let overall_status = if db_health.status == "healthy" {
        "healthy"
    } else {
        "degraded"
    };

    Json(DetailedHealthResponse {
        status: overall_status.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        components: HealthComponents {
            database: db_health,
            email: email_health,
        },
        info: HealthInfo {
            server_time: chrono::Utc::now().to_rfc3339(),
            environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
        },
    })
}

/// Prometheus-compatible metrics endpoint
pub async fn metrics(State(state): State<AppState>) -> impl IntoApiResponse {
    // Collect metrics
    let mut output = String::new();

    // Add help and type comments for each metric
    output.push_str("# HELP vaultara_info Vaultara server information\n");
    output.push_str("# TYPE vaultara_info gauge\n");
    output.push_str(&format!(
        "vaultara_info{{version=\"{}\"}} 1\n",
        env!("CARGO_PKG_VERSION")
    ));

    // Database pool metrics
    let pool_size = state.db.pool.size();
    let pool_idle = state.db.pool.num_idle();

    output.push_str("\n# HELP vaultara_db_pool_size Current database connection pool size\n");
    output.push_str("# TYPE vaultara_db_pool_size gauge\n");
    output.push_str(&format!("vaultara_db_pool_size {}\n", pool_size));

    output.push_str("\n# HELP vaultara_db_pool_idle Current number of idle database connections\n");
    output.push_str("# TYPE vaultara_db_pool_idle gauge\n");
    output.push_str(&format!("vaultara_db_pool_idle {}\n", pool_idle));

    // Get counts from database (these are quick queries)
    if let Ok(tenant_count) = state.db.count_tenants().await {
        output.push_str("\n# HELP vaultara_tenants_total Total number of active tenants\n");
        output.push_str("# TYPE vaultara_tenants_total gauge\n");
        output.push_str(&format!("vaultara_tenants_total {}\n", tenant_count));
    }

    if let Ok(user_count) = state.db.count_all_users().await {
        output.push_str("\n# HELP vaultara_users_total Total number of users across all tenants\n");
        output.push_str("# TYPE vaultara_users_total gauge\n");
        output.push_str(&format!("vaultara_users_total {}\n", user_count));
    }

    if let Ok(session_count) = state.db.count_active_sessions().await {
        output.push_str("\n# HELP vaultara_sessions_active Number of active sessions\n");
        output.push_str("# TYPE vaultara_sessions_active gauge\n");
        output.push_str(&format!("vaultara_sessions_active {}\n", session_count));
    }

    if let Ok(client_count) = state.db.count_all_clients().await {
        output.push_str("\n# HELP vaultara_oauth_clients_total Total number of OAuth clients\n");
        output.push_str("# TYPE vaultara_oauth_clients_total gauge\n");
        output.push_str(&format!("vaultara_oauth_clients_total {}\n", client_count));
    }

    // Uptime metric
    output.push_str("\n# HELP vaultara_uptime_seconds Server uptime in seconds\n");
    output.push_str("# TYPE vaultara_uptime_seconds counter\n");
    output.push_str(&format!(
        "vaultara_uptime_seconds {}\n",
        get_uptime_seconds()
    ));

    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        output,
    )
}
