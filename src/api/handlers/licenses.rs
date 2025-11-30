//! License management handlers

use aide::OperationIo;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::AppState;
use crate::domain::entities::{License, LicenseTier};
use crate::domain::services::license_service::LicenseService;
use crate::dto::response::{ApiError, ApiResponse};

/// Get license for a tenant
pub async fn get_license(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<ApiResponse<License>>, ApiError> {
    let license = state
        .db
        .get_license_by_tenant(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("License not found"))?;

    Ok(Json(ApiResponse::success(license)))
}

/// Create or update license for a tenant
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct CreateLicenseRequest {
    pub license_key: String,
    pub founder_secret: Option<String>,
}

pub async fn create_license(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
    Json(request): Json<CreateLicenseRequest>,
) -> Result<(StatusCode, Json<ApiResponse<License>>), ApiError> {
    let license_service = LicenseService::new(state.db.clone());

    let is_founder = request.founder_secret.is_some() && request.license_key.starts_with("VX-");

    let license = license_service
        .create_license(
            tenant_id,
            &request.license_key,
            is_founder,
            request.founder_secret.as_deref(),
        )
        .await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(license))))
}

/// Validate license limits
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
pub struct LicenseLimitCheck {
    pub allowed: bool,
    pub current: i64,
    pub limit: Option<i32>,
    pub resource: String,
}

pub async fn check_license_limit(
    State(state): State<AppState>,
    Path((tenant_id, resource)): Path<(Uuid, String)>,
) -> Result<Json<LicenseLimitCheck>, ApiError> {
    let license_service = LicenseService::new(state.db.clone());

    // Get current count based on resource type
    let current_count = match resource.as_str() {
        "users" => state.db.count_users(tenant_id).await.unwrap_or(0),
        "groups" => state.db.count_groups(tenant_id).await.unwrap_or(0),
        "oauth_clients" => state.db.count_oauth_clients(tenant_id).await.unwrap_or(0),
        _ => 0,
    };

    let allowed = license_service
        .check_license_limits(tenant_id, &resource, current_count)
        .await
        .is_ok();

    let license = state
        .db
        .get_license_by_tenant(tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let limit = license.and_then(|l| match resource.as_str() {
        "users" => l.max_users,
        "groups" => l.max_groups,
        "oauth_clients" => l.max_oauth_clients,
        "identity_providers" => l.max_identity_providers,
        _ => None,
    });

    Ok(Json(LicenseLimitCheck {
        allowed,
        current: current_count,
        limit,
        resource,
    }))
}

/// Check if a feature is enabled
#[derive(Debug, Serialize, JsonSchema, OperationIo)]
pub struct FeatureCheck {
    pub enabled: bool,
    pub feature: String,
}

pub async fn check_feature(
    State(state): State<AppState>,
    Path((tenant_id, feature)): Path<(Uuid, String)>,
) -> Result<Json<FeatureCheck>, ApiError> {
    let license_service = LicenseService::new(state.db.clone());
    let enabled = license_service
        .check_feature(tenant_id, &feature)
        .await
        .unwrap_or(false);

    Ok(Json(FeatureCheck { enabled, feature }))
}

/// Generate a new license key (admin only)
#[derive(Debug, Deserialize, JsonSchema, OperationIo)]
pub struct GenerateLicenseKeyRequest {
    pub tier: String,
}

#[derive(Debug, Serialize, JsonSchema, OperationIo)]
pub struct GeneratedLicenseKey {
    pub license_key: String,
    pub tier: String,
}

pub async fn generate_license_key(
    Json(request): Json<GenerateLicenseKeyRequest>,
) -> Result<Json<GeneratedLicenseKey>, ApiError> {
    let tier = match request.tier.to_lowercase().as_str() {
        "free" => LicenseTier::Free,
        "starter" => LicenseTier::Starter,
        "professional" => LicenseTier::Professional,
        "enterprise" => LicenseTier::Enterprise,
        "founder" => LicenseTier::Founder,
        _ => return Err(ApiError::bad_request("Invalid license tier")),
    };

    let key = LicenseService::generate_license_key(&tier);

    Ok(Json(GeneratedLicenseKey {
        license_key: key,
        tier: request.tier,
    }))
}
