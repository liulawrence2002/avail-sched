use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use super::{AppState, AuthUser};
use crate::dto::{
    CreateCommentRequest, CreateEventRequest, CreateEventResponse, EventCommentResponse,
    EventDetailResponse, EventSummaryResponse, FinalSelectionDto, FinalizeEventRequest,
    JoinParticipantRequest, JoinParticipantResponse, LookupEventsRequest, NoteResponse,
    ParticipantAvailabilityResponse, PutAvailabilityRequest, ResultsResponse, SlotResultDto,
};
use crate::error::{ApiError, ApiResult};
use crate::repository::misc_repo;
use crate::service::results::Results;
use crate::service::{availability, event as event_service};
use crate::util::{ics, timefmt};

pub(crate) fn results_response(results: Results) -> ResultsResponse {
    ResultsResponse {
        public_id: results.public_id,
        timezone: results.timezone,
        participant_count: results.participant_count,
        respondent_count: results.respondent_count,
        final_selection: results.final_selection.map(|f| FinalSelectionDto {
            slot_start_utc: f.slot_start_utc,
            finalized_at: f.finalized_at,
        }),
        participant_details_visible: results.participant_details_visible,
        top_slots: results
            .top_slots
            .into_iter()
            .map(|s| SlotResultDto {
                slot_start_utc: s.slot_start_utc,
                score: s.score,
                percent_of_max: s.percent_of_max,
                yes_count: s.yes_count,
                maybe_count: s.maybe_count,
                bribe_count: s.bribe_count,
                no_count: s.no_count,
                can_attend: s.can_attend,
                cannot_attend: s.cannot_attend,
            })
            .collect(),
    }
}

fn host_token_header(headers: &HeaderMap) -> ApiResult<String> {
    headers
        .get("X-Host-Token")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .ok_or_else(|| {
            ApiError::BadRequest("Required request header 'X-Host-Token' is not present".into())
        })
}

pub async fn my_events(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<EventSummaryResponse>>> {
    Ok(Json(
        event_service::get_user_events(&state.pool, user.id).await?,
    ))
}

pub async fn create_event(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(req): Json<CreateEventRequest>,
) -> ApiResult<Json<CreateEventResponse>> {
    Ok(Json(
        event_service::create_event(&state.pool, &state.config.app_url, &req, Some(user.id))
            .await?,
    ))
}

pub async fn lookup_events(
    State(state): State<AppState>,
    Json(req): Json<LookupEventsRequest>,
) -> ApiResult<Json<Vec<EventSummaryResponse>>> {
    Ok(Json(
        event_service::lookup_events(&state.pool, &req.host_tokens).await?,
    ))
}

pub async fn get_event(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> ApiResult<Json<EventDetailResponse>> {
    Ok(Json(
        event_service::get_event_detail(&state.pool, &public_id).await?,
    ))
}

pub async fn join_participant(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    Json(req): Json<JoinParticipantRequest>,
) -> ApiResult<Json<JoinParticipantResponse>> {
    let (response, participant) =
        availability::join_participant(&state.pool, &state.config.app_url, &public_id, &req)
            .await?;
    if let Err(e) =
        crate::service::email::send_participant_welcome(&state.pool, &state.config, &participant)
            .await
    {
        tracing::warn!("welcome email failed: {e}");
    }
    Ok(Json(response))
}

pub async fn get_availability(
    State(state): State<AppState>,
    Path((public_id, token)): Path<(String, String)>,
) -> ApiResult<Json<ParticipantAvailabilityResponse>> {
    Ok(Json(
        availability::get_participant_availability(&state.pool, &public_id, &token).await?,
    ))
}

pub async fn put_availability(
    State(state): State<AppState>,
    Path((public_id, token)): Path<(String, String)>,
    Json(req): Json<PutAvailabilityRequest>,
) -> ApiResult<StatusCode> {
    availability::put_participant_availability(&state.pool, &public_id, &token, &req).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn public_results(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> ApiResult<Json<ResultsResponse>> {
    Ok(Json(results_response(
        event_service::public_results(&state.pool, &public_id).await?,
    )))
}

pub async fn finalize_event(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<FinalizeEventRequest>,
) -> ApiResult<StatusCode> {
    let host_token = host_token_header(&headers)?;
    let (event, participants) =
        event_service::finalize_event(&state.pool, &public_id, &host_token, &req.slot_start_utc)
            .await?;
    for participant in participants {
        if let Err(e) =
            crate::service::email::send_event_finalized(&state.config, &event, &participant).await
        {
            tracing::warn!("finalized email failed: {e}");
        }
    }
    Ok(StatusCode::OK)
}

pub async fn final_selection(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> ApiResult<Json<EventDetailResponse>> {
    Ok(Json(
        event_service::get_final_selection(&state.pool, &public_id).await?,
    ))
}

pub async fn final_ics(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> ApiResult<Response> {
    let event = event_service::find_event_by_public_id(&state.pool, &public_id).await?;
    if event.final_slot_start.is_none() {
        return Err(ApiError::NotFound("Event not finalized".into()));
    }
    let body = ics::generate(&event).map_err(ApiError::Internal)?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/calendar; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=event.ics",
            ),
        ],
        body,
    )
        .into_response())
}

pub async fn get_note(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> ApiResult<Response> {
    let event = event_service::find_event_by_public_id(&state.pool, &public_id).await?;
    match misc_repo::find_note_by_event_id(&state.pool, event.id).await? {
        Some(note) => Ok(Json(NoteResponse {
            id: note.id,
            content: note.content,
            created_at: timefmt::format_instant(note.created_at),
            updated_at: timefmt::format_instant(note.updated_at),
        })
        .into_response()),
        None => Ok(StatusCode::NO_CONTENT.into_response()),
    }
}

pub async fn get_comments(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> ApiResult<Json<Vec<EventCommentResponse>>> {
    let event = event_service::find_event_by_public_id(&state.pool, &public_id).await?;
    let comments = misc_repo::find_comments_by_event_id(&state.pool, event.id).await?;
    Ok(Json(
        comments
            .into_iter()
            .map(|c| EventCommentResponse {
                id: c.id,
                event_id: c.event_id,
                participant_id: c.participant_id,
                author_name: c.author_name,
                content: c.content,
                created_at: timefmt::format_instant(c.created_at),
            })
            .collect(),
    ))
}

pub async fn calendar(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<crate::dto::CalendarRequest>,
) -> ApiResult<Response> {
    let host_token = host_token_header(&headers)?;
    let event = event_service::find_event_by_public_id(&state.pool, &public_id).await?;
    if host_token != event.host_token {
        return Err(ApiError::Forbidden("Invalid host token".into()));
    }
    if !event.is_finalized() {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Event is not finalized" })),
        )
            .into_response());
    }
    if req.provider_user_id.trim().is_empty() {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "providerUserId required" })),
        )
            .into_response());
    }
    let Some(token) =
        misc_repo::find_user_token(&state.pool, "google", &req.provider_user_id).await?
    else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Google account not connected" })),
        )
            .into_response());
    };
    match crate::service::calendar::create_calendar_event(&token, &event).await {
        Ok(link) => Ok(Json(serde_json::json!({ "calendarLink": link })).into_response()),
        Err(e) => Ok((
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response()),
    }
}

pub async fn nudge(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Json<serde_json::Value>> {
    let host_token = host_token_header(&headers)?;
    let event = event_service::find_event_by_public_id(&state.pool, &public_id).await?;
    if host_token != event.host_token {
        return Err(ApiError::Forbidden("Invalid host token".into()));
    }
    let sent = crate::service::reminder::nudge_event(&state.pool, &state.config, &event).await?;
    Ok(Json(serde_json::json!({ "sent": sent })))
}

pub async fn post_comment(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<CreateCommentRequest>,
) -> ApiResult<Json<EventCommentResponse>> {
    let event = event_service::find_event_by_public_id(&state.pool, &public_id).await?;
    let content = req.content.trim();
    if content.is_empty() {
        return Err(ApiError::Validation("content is required".into()));
    }
    let host_token = headers.get("X-Host-Token").and_then(|v| v.to_str().ok());
    let participant_token = headers
        .get("X-Participant-Token")
        .and_then(|v| v.to_str().ok());

    let (participant_id, author_name) = if host_token == Some(event.host_token.as_str()) {
        (None, format!("{} (Host)", event.title))
    } else if let Some(token) = participant_token {
        let participant = crate::repository::participant_repo::find_by_token(&state.pool, token)
            .await?
            .filter(|p| p.event_id == event.id)
            .ok_or_else(|| ApiError::Unauthorized("Invalid participant token".into()))?;
        (Some(participant.id), participant.display_name)
    } else {
        return Err(ApiError::Unauthorized(
            "Host or participant token required".into(),
        ));
    };

    let comment = misc_repo::insert_comment(
        &state.pool,
        event.id,
        participant_id,
        &author_name,
        content,
        chrono::Utc::now(),
    )
    .await?;
    Ok(Json(EventCommentResponse {
        id: comment.id,
        event_id: comment.event_id,
        participant_id: comment.participant_id,
        author_name: comment.author_name,
        content: comment.content,
        created_at: timefmt::format_instant(comment.created_at),
    }))
}
