use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Duration, Utc};
use serde_json::{json, Value};

use super::AppState;
use crate::error::ApiResult;
use crate::repository::misc_repo;
use crate::service::calendar;

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub async fn google_url(State(state): State<AppState>) -> Response {
    if state.config.google_client_id.trim().is_empty() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "Google OAuth not configured" })),
        )
            .into_response();
    }
    let redirect = calendar::oauth_redirect_uri(&state.config.app_url);
    match calendar::authorize_url(&state.config.google_client_id, &redirect) {
        Ok(url) => Json(json!({ "url": url })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn google_callback(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> ApiResult<Response> {
    let Some(code) = params.get("code") else {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "code is required" })),
        )
            .into_response());
    };
    let redirect_uri = calendar::oauth_redirect_uri(&state.config.app_url);
    let form = format!(
        "code={}&client_id={}&client_secret={}&redirect_uri={}&grant_type=authorization_code",
        percent_encode(code),
        percent_encode(&state.config.google_client_id),
        percent_encode(&state.config.google_client_secret),
        percent_encode(&redirect_uri),
    );
    let client = reqwest::Client::new();
    let token_response = client
        .post("https://oauth2.googleapis.com/token")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(form)
        .send()
        .await;

    let Ok(token_response) = token_response else {
        return Ok(redirect_to(&format!(
            "{}/settings?google=error",
            state.config.app_url
        )));
    };
    if !token_response.status().is_success() {
        return Ok(redirect_to(&format!(
            "{}/settings?google=error",
            state.config.app_url
        )));
    }
    let data: Value = token_response.json().await.unwrap_or(Value::Null);
    let access_token = data
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let refresh_token = data.get("refresh_token").and_then(Value::as_str);
    let expires_at = data
        .get("expires_in")
        .and_then(Value::as_i64)
        .map(|secs| Utc::now() + Duration::seconds(secs));

    let provider_user_id = match client
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(access_token)
        .send()
        .await
    {
        Ok(response) => response
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v.get("id").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(|| "unknown".to_string()),
        Err(_) => "unknown".to_string(),
    };

    misc_repo::upsert_user_token(
        &state.pool,
        "google",
        &provider_user_id,
        access_token,
        refresh_token,
        expires_at,
    )
    .await?;

    Ok(redirect_to(&format!(
        "{}/settings?google=connected&userId={}",
        state.config.app_url, provider_user_id
    )))
}

fn redirect_to(location: &str) -> Response {
    (
        StatusCode::FOUND,
        [(header::LOCATION, location.to_string())],
    )
        .into_response()
}
