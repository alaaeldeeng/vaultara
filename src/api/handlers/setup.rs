//! Setup handlers for first-time configuration

use axum::{Json, extract::State, http::StatusCode};

use crate::api::AppState;
use crate::domain::entities::{SetupRequest, SetupResponse, SetupStatusResponse};
use crate::domain::services::setup_service::SetupService;
use crate::dto::response::ApiError;

/// Get setup status
pub async fn get_setup_status(
    State(state): State<AppState>,
) -> Result<Json<SetupStatusResponse>, ApiError> {
    let setup_service = SetupService::new(state.db.clone());
    let status = setup_service.get_status().await?;
    Ok(Json(status))
}

/// Check if setup is required (lightweight check)
pub async fn requires_setup(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let setup_service = SetupService::new(state.db.clone());
    let requires = setup_service.requires_setup().await?;
    Ok(Json(serde_json::json!({
        "requires_setup": requires
    })))
}

/// Perform initial setup
pub async fn perform_setup(
    State(state): State<AppState>,
    Json(request): Json<SetupRequest>,
) -> Result<(StatusCode, Json<SetupResponse>), ApiError> {
    let setup_service = SetupService::new(state.db.clone());

    // Check if setup is required
    if !setup_service.requires_setup().await? {
        return Err(ApiError::bad_request("System is already configured"));
    }

    let response = setup_service.perform_setup(request).await?;

    Ok((StatusCode::CREATED, Json(response)))
}
