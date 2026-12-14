use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use super::AppState;
use crate::error::ApiError;

/// Temporary endpoint body until its service is ported. Replaced slice by slice.
pub async fn not_implemented() -> ApiError {
    ApiError::NotFound("Not implemented in this build yet".into())
}

pub async fn ai_status(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "available": !state.config.gemini_api_key.trim().is_empty() }))
}
