use axum::{routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::SqlitePool;

use crate::config::Config;

pub fn router(pool: SqlitePool, config: Config) -> Router {
    Router::new()
        .route("/actuator/health", get(health))
        .route("/api/health", get(health))
        .with_state(AppState { pool, config })
}

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Config,
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "UP" }))
}
