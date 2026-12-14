pub mod ai_routes;
pub mod auth_routes;
pub mod event_routes;
pub mod host_routes;
pub mod oauth_routes;

use axum::extract::{FromRequestParts, State};
use axum::http::header;
use axum::http::request::Parts;
use axum::http::Uri;
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, patch, post, put};
use axum::{Json, Router};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::path::{Component, Path, PathBuf};

use crate::config::Config;
use crate::error::ApiError;
use crate::model::misc::User;
use crate::service::auth::user_from_bearer;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Config,
    pub static_dir: Option<PathBuf>,
}

/// Authenticated user, required by account-scoped endpoints.
pub struct AuthUser(pub User);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let authorization = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok());
        match user_from_bearer(&state.pool, &state.config.jwt_secret, authorization).await {
            Some(user) => Ok(AuthUser(user)),
            None => Err(ApiError::Unauthorized("Authentication required".into())),
        }
    }
}

/// Full app: JSON API plus the built SPA from `STATIC_DIR` (default `../frontend/dist`).
pub fn router(pool: SqlitePool, config: Config) -> Router {
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "../frontend/dist".to_string());
    router_with_static(pool, config, Some(PathBuf::from(static_dir)))
}

pub fn router_with_static(pool: SqlitePool, config: Config, static_dir: Option<PathBuf>) -> Router {
    let api = Router::new()
        .route("/actuator/health", get(health))
        .route("/api/health", get(health))
        // auth
        .route("/api/auth/register", post(auth_routes::register))
        .route("/api/auth/login", post(auth_routes::login))
        // events, guests and host-token access
        .route("/api/user/events", get(event_routes::my_events))
        .route("/api/events", post(event_routes::create_event))
        .route("/api/events/lookup", post(event_routes::lookup_events))
        .route("/api/events/{public_id}", get(event_routes::get_event))
        .route(
            "/api/events/{public_id}/participants",
            post(event_routes::join_participant),
        )
        .route(
            "/api/events/{public_id}/participants/{token}/availability",
            get(event_routes::get_availability).put(event_routes::put_availability),
        )
        .route(
            "/api/events/{public_id}/results",
            get(event_routes::public_results),
        )
        .route(
            "/api/events/{public_id}/finalize",
            post(event_routes::finalize_event),
        )
        .route(
            "/api/events/{public_id}/final",
            get(event_routes::final_selection),
        )
        .route(
            "/api/events/{public_id}/final.ics",
            get(event_routes::final_ics),
        )
        .route("/api/events/{public_id}/notes", get(event_routes::get_note))
        .route(
            "/api/events/{public_id}/comments",
            get(event_routes::get_comments).post(event_routes::post_comment),
        )
        // host workspace
        .route(
            "/api/host/{host_token}/results",
            get(host_routes::host_results),
        )
        .route(
            "/api/host/{host_token}",
            patch(host_routes::update_event).delete(host_routes::delete_event),
        )
        .route("/api/host/{host_token}/notes", put(host_routes::save_note))
        .route(
            "/api/host/{host_token}/suggestions",
            get(host_routes::suggestions),
        )
        .route(
            "/api/host/{host_token}/ai-suggestions",
            get(ai_routes::ai_suggestions),
        )
        .route(
            "/api/host/{host_token}/chat",
            get(ai_routes::chat_history).post(ai_routes::chat),
        )
        .route(
            "/api/host/{host_token}/agent-actions",
            get(host_routes::agent_actions),
        )
        .route(
            "/api/host/{host_token}/generate-prep",
            post(ai_routes::generate_prep),
        )
        .route(
            "/api/host/{host_token}/generate-followup",
            post(ai_routes::generate_followup),
        )
        .route("/api/events/{public_id}/nudge", post(event_routes::nudge))
        .route(
            "/api/events/{public_id}/calendar",
            post(event_routes::calendar),
        )
        // templates
        .route(
            "/api/templates",
            get(host_routes::list_templates).post(host_routes::create_template),
        )
        .route(
            "/api/templates/{id}",
            get(host_routes::get_template).delete(host_routes::delete_template),
        )
        // AI
        .route("/api/ai/status", get(ai_routes::ai_status))
        .route("/api/ai/parse-event", post(ai_routes::parse_event))
        .route(
            "/api/ai/parse-recurrence",
            post(ai_routes::parse_recurrence),
        )
        .route("/api/ai/create-series", post(ai_routes::create_series))
        .route("/api/insights", post(ai_routes::get_insights))
        // OAuth
        .route("/api/oauth/google/url", get(oauth_routes::google_url))
        .route(
            "/api/oauth/google/callback",
            get(oauth_routes::google_callback),
        )
        // Unknown API paths stay JSON instead of falling through to the SPA.
        .route("/api/{*rest}", any(api_not_found));

    let app = api.fallback(spa_fallback);
    app.with_state(AppState {
        pool,
        config,
        static_dir,
    })
}

async fn api_not_found() -> ApiError {
    ApiError::NotFound("Not found".into())
}

async fn spa_fallback(State(state): State<AppState>, uri: Uri) -> Response {
    let Some(dir) = state.static_dir.as_ref() else {
        return axum::http::StatusCode::NOT_FOUND.into_response();
    };
    let rel = uri.path().trim_start_matches('/');
    if Path::new(rel)
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return axum::http::StatusCode::NOT_FOUND.into_response();
    }
    let mut path = dir.join(rel);
    if rel.is_empty() || path.is_dir() || !path.is_file() {
        path = dir.join("index.html");
    }
    match tokio::fs::read(&path).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, mime_for(&path))], bytes).into_response(),
        Err(_) => axum::http::StatusCode::NOT_FOUND.into_response(),
    }
}

fn mime_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "UP" }))
}
