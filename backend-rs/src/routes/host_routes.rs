use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;

use super::{event_routes::results_response, AppState};
use crate::dto::{
    CreateTemplateRequest, EventTemplateResponse, NoteResponse, ResultsResponse, SaveNoteRequest,
    SlotSuggestionDto, UpdateEventRequest,
};
use crate::error::{ApiError, ApiResult};
use crate::model::misc::EventTemplate;
use crate::repository::misc_repo;
use crate::service::{event as event_service, suggestion};
use crate::util::timefmt;

pub async fn host_results(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> ApiResult<Json<ResultsResponse>> {
    Ok(Json(results_response(
        event_service::host_results(&state.pool, &host_token).await?,
    )))
}

pub async fn update_event(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
    Json(req): Json<UpdateEventRequest>,
) -> ApiResult<StatusCode> {
    event_service::update_event(&state.pool, &host_token, &req).await?;
    Ok(StatusCode::OK)
}

pub async fn delete_event(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> ApiResult<StatusCode> {
    event_service::delete_event(&state.pool, &host_token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn save_note(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
    Json(req): Json<SaveNoteRequest>,
) -> ApiResult<Json<NoteResponse>> {
    let content = req.content.trim();
    if content.is_empty() {
        return Err(ApiError::Validation("content is required".into()));
    }
    if content.chars().count() > 20000 {
        return Err(ApiError::Validation("content is too long".into()));
    }
    let event = event_service::find_event_by_host_token(&state.pool, &host_token).await?;
    let now = Utc::now();
    let note = match misc_repo::find_note_by_event_id(&state.pool, event.id).await? {
        Some(existing) => {
            misc_repo::update_note(&state.pool, existing.id, event.id, content, now).await?;
            crate::model::misc::EventNote {
                content: content.to_string(),
                updated_at: now,
                ..existing
            }
        }
        None => misc_repo::insert_note(&state.pool, event.id, content, now).await?,
    };
    Ok(Json(NoteResponse {
        id: note.id,
        content: note.content,
        created_at: timefmt::format_instant(note.created_at),
        updated_at: timefmt::format_instant(note.updated_at),
    }))
}

pub async fn suggestions(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> ApiResult<Json<Vec<SlotSuggestionDto>>> {
    let results = event_service::host_results(&state.pool, &host_token).await?;
    Ok(Json(suggestion::suggestions(&results)))
}

pub async fn ai_suggestions(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    let results = event_service::host_results(&state.pool, &host_token).await?;
    let suggestions = suggestion::suggestions(&results);
    Ok(Json(serde_json::json!({
        "aiEnhanced": false,
        "suggestions": suggestions,
    })))
}

fn template_response(t: EventTemplate) -> EventTemplateResponse {
    EventTemplateResponse {
        id: t.id,
        name: t.name,
        description: t.description,
        timezone: t.timezone,
        slot_minutes: t.slot_minutes,
        duration_minutes: t.duration_minutes,
        daily_start_time: t.daily_start_time,
        daily_end_time: t.daily_end_time,
        results_visibility: t.results_visibility,
        location: t.location,
        meeting_url: t.meeting_url,
        created_at: t.created_at.map(timefmt::format_instant),
    }
}

pub async fn list_templates(State(state): State<AppState>) -> ApiResult<Json<Vec<EventTemplateResponse>>> {
    let templates = misc_repo::find_all_templates(&state.pool).await?;
    Ok(Json(templates.into_iter().map(template_response).collect()))
}

pub async fn create_template(
    State(state): State<AppState>,
    Json(req): Json<CreateTemplateRequest>,
) -> ApiResult<Json<EventTemplateResponse>> {
    if req.name.trim().is_empty() {
        return Err(ApiError::Validation("name is required".into()));
    }
    let template = EventTemplate {
        id: 0,
        name: req.name.trim().to_string(),
        description: req.description,
        timezone: req.timezone,
        slot_minutes: req.slot_minutes,
        duration_minutes: req.duration_minutes,
        daily_start_time: req.daily_start_time,
        daily_end_time: req.daily_end_time,
        results_visibility: req.results_visibility,
        location: req.location,
        meeting_url: req.meeting_url,
        created_at: None,
    };
    let saved = misc_repo::insert_template(&state.pool, &template).await?;
    Ok(Json(template_response(saved)))
}

pub async fn get_template(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> ApiResult<Json<EventTemplateResponse>> {
    misc_repo::find_template_by_id(&state.pool, id)
        .await?
        .map(|t| Json(template_response(t)))
        .ok_or_else(|| ApiError::NotFound("Template not found".into()))
}

pub async fn delete_template(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    misc_repo::delete_template(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
