use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use super::AppState;
use crate::dto::{
    ChatMessageResponse, ChatRequest, CreateEventRequest, CreateEventResponse, CreateSeriesRequest,
    FollowupRequest, InsightDto, InsightsRequest, RecurrenceRequest, TextRequest,
};
use crate::error::{ApiError, ApiResult};
use crate::repository::participant_repo;
use crate::service::ai::{extract_json_array, AiService};
use crate::service::{auth, chat, event as event_service, insights, suggestion};
use crate::util::timefmt;

/// Java controllers return bare `{"message": ...}` maps for AI input errors,
/// while service errors keep the standard `{message, errors}` body.
pub enum AiRouteError {
    Plain(StatusCode, String),
    Api(ApiError),
}

impl AiRouteError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self::Plain(StatusCode::BAD_REQUEST, message.into())
    }
}

impl From<ApiError> for AiRouteError {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

impl From<anyhow::Error> for AiRouteError {
    fn from(error: anyhow::Error) -> Self {
        Self::Api(ApiError::Internal(error))
    }
}

impl IntoResponse for AiRouteError {
    fn into_response(self) -> Response {
        match self {
            AiRouteError::Plain(status, message) => {
                (status, Json(json!({ "message": message }))).into_response()
            }
            AiRouteError::Api(error) => error.into_response(),
        }
    }
}

fn ai(state: &AppState) -> AiService {
    AiService::from_config(&state.config)
}

pub async fn ai_status(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "available": ai(&state).is_available() }))
}

pub async fn parse_event(
    State(state): State<AppState>,
    Json(req): Json<TextRequest>,
) -> Result<Json<Value>, AiRouteError> {
    let ai = ai(&state);
    if !ai.is_available() {
        return Ok(Json(json!({ "available": false, "parsed": {} })));
    }
    let text = req.text.unwrap_or_default();
    if text.trim().is_empty() {
        return Err(AiRouteError::bad_request("Text is required"));
    }
    let parsed = ai.parse_event_description(&text).await;
    Ok(Json(json!({ "available": true, "parsed": parsed })))
}

pub async fn parse_recurrence(
    State(state): State<AppState>,
    Json(req): Json<RecurrenceRequest>,
) -> Result<Json<Value>, AiRouteError> {
    let ai = ai(&state);
    if !ai.is_available() {
        return Ok(Json(json!({ "available": false, "dates": [] })));
    }
    let text = req.text.unwrap_or_default();
    if text.trim().is_empty() {
        return Err(AiRouteError::bad_request("Text is required"));
    }
    let timezone = req.timezone.unwrap_or_else(|| "UTC".to_string());
    let dates = ai.parse_recurrence(&text, &timezone).await;
    Ok(Json(json!({ "available": true, "dates": dates })))
}

pub async fn create_series(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateSeriesRequest>,
) -> Result<Json<Vec<CreateEventResponse>>, AiRouteError> {
    let CreateSeriesRequest { event_data, dates } = req;
    let Some(event_data) = event_data else {
        return Err(AiRouteError::bad_request(
            "eventData and dates are required",
        ));
    };
    if dates.is_empty() {
        return Err(AiRouteError::bad_request(
            "eventData and dates are required",
        ));
    }

    let Value::Object(mut event_data) = event_data else {
        return Err(AiRouteError::bad_request("eventData must be an object"));
    };
    // The per-occurrence dates win; fill the base request so deserialization
    // does not demand fields the series endpoint overrides anyway.
    let first = &dates[0];
    event_data
        .entry("startDate".to_string())
        .or_insert_with(|| json!(first.start_date));
    event_data.entry("endDate".to_string()).or_insert_with(|| {
        json!(first
            .end_date
            .clone()
            .unwrap_or_else(|| first.start_date.clone()))
    });
    let base: CreateEventRequest = serde_json::from_value(Value::Object(event_data))
        .map_err(|e| AiRouteError::bad_request(format!("Invalid eventData: {e}")))?;

    // The Java endpoint accepts an anonymous caller; the principal is optional.
    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    let user_id = auth::user_from_bearer(&state.pool, &state.config.jwt_secret, authorization)
        .await
        .map(|user| user.id);

    let created = event_service::create_event_series(
        &state.pool,
        &state.config.app_url,
        &base,
        &dates,
        user_id,
    )
    .await?;
    Ok(Json(created))
}

pub async fn get_insights(
    State(state): State<AppState>,
    Json(req): Json<InsightsRequest>,
) -> ApiResult<Json<Vec<InsightDto>>> {
    if req.host_tokens.is_empty() {
        return Ok(Json(Vec::new()));
    }
    Ok(Json(
        insights::generate_for_host_tokens(&state.pool, &req.host_tokens).await?,
    ))
}

pub async fn chat(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
    Json(req): Json<ChatRequest>,
) -> Result<Json<Value>, AiRouteError> {
    let message = req.message.unwrap_or_default();
    if message.trim().is_empty() {
        return Err(AiRouteError::bad_request("Message is required"));
    }
    let reply = chat::chat(&state.pool, &ai(&state), &host_token, &message).await?;
    Ok(Json(reply))
}

pub async fn chat_history(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> ApiResult<Json<Vec<ChatMessageResponse>>> {
    Ok(Json(chat::history(&state.pool, &host_token).await?))
}

pub async fn generate_prep(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> Result<Json<Value>, AiRouteError> {
    let ai = ai(&state);
    if !ai.is_available() {
        return Ok(Json(json!({ "available": false, "content": "" })));
    }
    let event = event_service::find_event_by_host_token(&state.pool, &host_token).await?;
    let participants = participant_repo::find_by_event_id(&state.pool, event.id).await?;
    let names: Vec<String> = participants
        .into_iter()
        .map(|participant| participant.display_name)
        .collect();
    let final_time = event
        .final_slot_start
        .map(timefmt::format_instant)
        .unwrap_or_else(|| "Not yet finalized".to_string());

    // Notes are not loaded on this path in the Java controller either.
    match ai
        .generate_meeting_prep(
            &event.title,
            event.description.as_deref(),
            &names,
            None,
            &final_time,
        )
        .await
    {
        None => Ok(Json(json!({ "available": false, "content": "" }))),
        Some(content) => Ok(Json(json!({ "available": true, "content": content }))),
    }
}

pub async fn generate_followup(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
    Json(req): Json<FollowupRequest>,
) -> Result<Json<Value>, AiRouteError> {
    let ai = ai(&state);
    if !ai.is_available() {
        return Ok(Json(
            json!({ "available": false, "subject": "", "body": "" }),
        ));
    }
    let variant = req.variant.unwrap_or_else(|| "confirmation".to_string());
    let event = event_service::find_event_by_host_token(&state.pool, &host_token).await?;
    let participants = participant_repo::find_by_event_id(&state.pool, event.id).await?;
    let names: Vec<String> = participants
        .into_iter()
        .map(|participant| participant.display_name)
        .collect();
    let final_time = event
        .final_slot_start
        .map(timefmt::format_instant)
        .unwrap_or_default();

    let result = ai
        .generate_followup(&variant, &event.title, &final_time, &names)
        .await;
    let subject = result
        .get("subject")
        .cloned()
        .unwrap_or_else(|| event.title.clone());
    let body = result.get("body").cloned().unwrap_or_default();
    Ok(Json(
        json!({ "available": true, "subject": subject, "body": body }),
    ))
}

pub async fn ai_suggestions(
    State(state): State<AppState>,
    Path(host_token): Path<String>,
) -> ApiResult<Json<Value>> {
    let results = event_service::host_results(&state.pool, &host_token).await?;
    let suggestions = suggestion::suggestions(&results);

    let ai = ai(&state);
    if !ai.is_available() || suggestions.is_empty() {
        return Ok(Json(
            json!({ "aiEnhanced": false, "suggestions": suggestions }),
        ));
    }

    let event = event_service::find_event_by_host_token(&state.pool, &host_token).await?;
    let slot_data: Vec<Value> = suggestions
        .iter()
        .map(|s| {
            json!({
                "slotStartUtc": s.slot_start_utc,
                "yesCount": s.yes_count,
                "maybeCount": s.maybe_count,
                "bribeCount": s.bribe_count,
                "noCount": s.no_count,
                "confidenceScore": s.confidence_score,
                "reasoning": s.reasoning,
            })
        })
        .collect();

    if let Some(ai_reasoning) = ai
        .generate_suggestion_reasoning(&event.title, &slot_data)
        .await
    {
        if let Ok(Value::Array(ai_slots)) =
            serde_json::from_str::<Value>(extract_json_array(&ai_reasoning))
        {
            let enhanced: Vec<_> = suggestions
                .into_iter()
                .map(|mut suggestion| {
                    if let Some(ai_slot) = ai_slots.iter().find(|slot| {
                        slot.get("slotStartUtc").and_then(Value::as_str)
                            == Some(suggestion.slot_start_utc.as_str())
                    }) {
                        if let Some(reasoning) = ai_slot.get("reasoning").and_then(Value::as_str) {
                            suggestion.reasoning = reasoning.to_string();
                        }
                    }
                    suggestion
                })
                .collect();
            return Ok(Json(json!({ "aiEnhanced": true, "suggestions": enhanced })));
        }
    }

    Ok(Json(
        json!({ "aiEnhanced": false, "suggestions": suggestions }),
    ))
}
