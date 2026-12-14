use axum::extract::State;
use axum::Json;

use super::AppState;
use crate::dto::{AuthResponse, LoginRequest, RegisterRequest};
use crate::error::ApiResult;
use crate::service::auth;

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> ApiResult<Json<AuthResponse>> {
    Ok(Json(
        auth::register(&state.pool, &state.config.jwt_secret, &req).await?,
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<Json<AuthResponse>> {
    Ok(Json(
        auth::login(&state.pool, &state.config.jwt_secret, &req).await?,
    ))
}
