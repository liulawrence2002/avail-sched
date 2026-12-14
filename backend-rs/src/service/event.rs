use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use sqlx::SqlitePool;

use crate::dto::{
    CreateEventRequest, CreateEventResponse, EventDetailResponse, EventSummaryResponse,
    FinalSelectionDto, StatsDto, UpdateEventRequest,
};
use crate::error::{ApiError, ApiResult};
use crate::model::event::{Event, ResultsVisibility};
use crate::model::participant::Participant;
use crate::repository::{event_repo, participant_repo};
use crate::service::results::results_for_event;
use crate::util::{slots, timefmt, token};

pub const VALID_DURATIONS: [i32; 3] = [30, 60, 90];

#[derive(Clone, Debug)]
pub struct ValidatedEvent {
    pub title: String,
    pub description: Option<String>,
    pub timezone: String,
    pub slot_minutes: i32,
    pub duration_minutes: i32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub daily_start_time: NaiveTime,
    pub daily_end_time: NaiveTime,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub results_visibility: ResultsVisibility,
    pub deadline: Option<DateTime<Utc>>,
    pub auto_finalize: bool,
    pub agent_enabled: bool,
}

fn trim_opt(value: &Option<String>) -> Option<String> {
    value
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn parse_date(raw: &str) -> ApiResult<NaiveDate> {
    timefmt::parse_date(raw).map_err(|_| {
        ApiError::Validation("Invalid date format, expected ISO-8601 (yyyy-MM-dd)".into())
    })
}

fn parse_time(raw: &str) -> ApiResult<NaiveTime> {
    timefmt::parse_time(raw)
        .map_err(|_| ApiError::Validation("Invalid time format, expected HH:mm".into()))
}

pub fn validate_create_request(req: &CreateEventRequest) -> ApiResult<ValidatedEvent> {
    if !VALID_DURATIONS.contains(&req.duration_minutes) {
        return Err(ApiError::Validation(
            "durationMinutes must be 30, 60, or 90".into(),
        ));
    }
    if req.slot_minutes <= 0 {
        return Err(ApiError::Validation("slotMinutes must be positive".into()));
    }
    if req.duration_minutes % req.slot_minutes != 0 {
        return Err(ApiError::Validation(
            "durationMinutes must be divisible by slotMinutes".into(),
        ));
    }
    let start_date = parse_date(&req.start_date)?;
    let end_date = parse_date(&req.end_date)?;
    if end_date < start_date {
        return Err(ApiError::Validation(
            "endDate must be on or after startDate".into(),
        ));
    }
    let daily_start_time = parse_time(&req.daily_start_time)?;
    let daily_end_time = parse_time(&req.daily_end_time)?;
    if daily_end_time <= daily_start_time {
        return Err(ApiError::Validation(
            "dailyEndTime must be after dailyStartTime".into(),
        ));
    }
    if req.timezone.parse::<Tz>().is_err() {
        return Err(ApiError::Validation("Invalid timezone".into()));
    }
    let results_visibility = match &req.results_visibility {
        Some(raw) => ResultsVisibility::parse(raw).ok_or_else(|| {
            ApiError::Validation("resultsVisibility must be aggregate_public or host_only".into())
        })?,
        None => ResultsVisibility::AggregatePublic,
    };
    let deadline = match &req.deadline {
        Some(raw) if !raw.trim().is_empty() => Some(timefmt::parse_instant(raw).map_err(|_| {
            ApiError::Validation("Invalid deadline format, expected ISO-8601 instant".into())
        })?),
        _ => None,
    };
    Ok(ValidatedEvent {
        title: req.title.trim().to_string(),
        description: trim_opt(&req.description),
        timezone: req.timezone.clone(),
        slot_minutes: req.slot_minutes,
        duration_minutes: req.duration_minutes,
        start_date,
        end_date,
        daily_start_time,
        daily_end_time,
        location: trim_opt(&req.location),
        meeting_url: trim_opt(&req.meeting_url),
        results_visibility,
        deadline,
        auto_finalize: req.auto_finalize.unwrap_or(false),
        agent_enabled: req.agent_enabled.unwrap_or(false),
    })
}

pub async fn create_event(
    pool: &SqlitePool,
    app_url: &str,
    req: &CreateEventRequest,
    user_id: Option<i64>,
) -> ApiResult<CreateEventResponse> {
    let validated = validate_create_request(req)?;
    let mut event = Event {
        public_id: token::generate_public_id(),
        host_token: token::generate_host_token(),
        title: validated.title,
        description: validated.description,
        timezone: validated.timezone,
        slot_minutes: validated.slot_minutes,
        duration_minutes: validated.duration_minutes,
        start_date: validated.start_date,
        end_date: validated.end_date,
        daily_start_time: validated.daily_start_time,
        daily_end_time: validated.daily_end_time,
        location: validated.location,
        meeting_url: validated.meeting_url,
        results_visibility: validated.results_visibility,
        view_count: 0,
        respondent_count: 0,
        created_at: Some(Utc::now()),
        deadline: validated.deadline,
        auto_finalize: validated.auto_finalize,
        agent_enabled: validated.agent_enabled,
        user_id,
        ..Default::default()
    };
    event_repo::insert(pool, &mut event).await?;
    Ok(CreateEventResponse {
        host_link: format!("{app_url}/host/{}", event.host_token),
        public_id: event.public_id,
        host_token: event.host_token,
    })
}

pub async fn find_event_by_public_id(pool: &SqlitePool, public_id: &str) -> ApiResult<Event> {
    event_repo::find_by_public_id(pool, public_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("Event not found".into()))
}

pub async fn find_event_by_host_token(pool: &SqlitePool, host_token: &str) -> ApiResult<Event> {
    event_repo::find_by_host_token(pool, host_token)
        .await?
        .ok_or_else(|| ApiError::NotFound("Event not found".into()))
}

fn final_selection(event: &Event) -> Option<FinalSelectionDto> {
    event.final_slot_start.map(|slot| FinalSelectionDto {
        slot_start_utc: timefmt::format_instant(slot),
        finalized_at: event.finalized_at.map(timefmt::format_instant),
    })
}

fn detail_response(
    event: &Event,
    view_count: i32,
    candidate_slots: Vec<String>,
) -> EventDetailResponse {
    EventDetailResponse {
        public_id: event.public_id.clone(),
        title: event.title.clone(),
        description: event.description.clone(),
        timezone: event.timezone.clone(),
        slot_minutes: event.slot_minutes,
        duration_minutes: event.duration_minutes,
        start_date: timefmt::format_date(event.start_date),
        end_date: timefmt::format_date(event.end_date),
        daily_start_time: timefmt::format_time(event.daily_start_time),
        daily_end_time: timefmt::format_time(event.daily_end_time),
        location: event.location.clone(),
        meeting_url: event.meeting_url.clone(),
        results_visibility: event.results_visibility.as_str().to_string(),
        candidate_slots_utc: candidate_slots,
        stats: StatsDto {
            view_count,
            respondent_count: event.respondent_count,
        },
        final_selection: final_selection(event),
    }
}

fn candidate_slots(event: &Event) -> ApiResult<Vec<String>> {
    let slots = slots::generate_slots_utc(
        event.start_date,
        event.end_date,
        event.daily_start_time,
        event.daily_end_time,
        event.slot_minutes as i64,
        &event.timezone,
    )
    .map_err(ApiError::Internal)?;
    Ok(slots.into_iter().map(timefmt::format_instant).collect())
}

pub async fn get_event_detail(
    pool: &SqlitePool,
    public_id: &str,
) -> ApiResult<EventDetailResponse> {
    let event = find_event_by_public_id(pool, public_id).await?;
    event_repo::increment_view_count(pool, public_id).await?;
    let candidate_slots = candidate_slots(&event)?;
    Ok(detail_response(
        &event,
        event.view_count + 1,
        candidate_slots,
    ))
}

pub async fn get_final_selection(
    pool: &SqlitePool,
    public_id: &str,
) -> ApiResult<EventDetailResponse> {
    let event = find_event_by_public_id(pool, public_id).await?;
    if event.final_slot_start.is_none() {
        return Err(ApiError::NotFound("Event not finalized".into()));
    }
    let candidate_slots = candidate_slots(&event)?;
    Ok(detail_response(&event, event.view_count, candidate_slots))
}

/// Finalizes the event and returns it with the final slot applied, plus the
/// participants to notify. The stale-object bug from the Java version (emails
/// saw a null final slot) cannot recur here.
pub async fn finalize_event(
    pool: &SqlitePool,
    public_id: &str,
    host_token: &str,
    slot_start_utc: &str,
) -> ApiResult<(Event, Vec<Participant>)> {
    let mut event = find_event_by_public_id(pool, public_id).await?;
    if event.host_token != host_token {
        return Err(ApiError::Validation("Invalid host token".into()));
    }
    if event.is_finalized() {
        return Err(ApiError::Conflict("Event already finalized".into()));
    }
    let slot_start = timefmt::parse_instant(slot_start_utc)
        .map_err(|_| ApiError::Validation("Invalid slotStartUtc format".into()))?;
    let valid = slots::generate_slots_utc(
        event.start_date,
        event.end_date,
        event.daily_start_time,
        event.daily_end_time,
        event.slot_minutes as i64,
        &event.timezone,
    )
    .map_err(ApiError::Internal)?;
    if !valid.contains(&slot_start) {
        return Err(ApiError::Validation("Invalid slot for this event".into()));
    }
    let finalized_at = Utc::now();
    event_repo::finalize(pool, event.id, slot_start, finalized_at).await?;
    event.final_slot_start = Some(slot_start);
    event.finalized_at = Some(finalized_at);
    let participants = participant_repo::find_by_event_id(pool, event.id).await?;
    Ok((event, participants))
}

pub async fn update_event(
    pool: &SqlitePool,
    host_token: &str,
    req: &UpdateEventRequest,
) -> ApiResult<Event> {
    let mut event = find_event_by_host_token(pool, host_token).await?;
    if event.is_finalized() {
        return Err(ApiError::Conflict("Cannot edit a finalized event".into()));
    }
    let as_create = CreateEventRequest {
        title: req.title.clone(),
        description: req.description.clone(),
        timezone: req.timezone.clone(),
        slot_minutes: req.slot_minutes,
        duration_minutes: req.duration_minutes,
        start_date: req.start_date.clone(),
        end_date: req.end_date.clone(),
        daily_start_time: req.daily_start_time.clone(),
        daily_end_time: req.daily_end_time.clone(),
        location: req.location.clone(),
        meeting_url: req.meeting_url.clone(),
        results_visibility: req.results_visibility.clone(),
        deadline: None,
        auto_finalize: None,
        agent_enabled: None,
    };
    let validated = validate_create_request(&as_create)?;
    event.title = validated.title;
    event.description = validated.description;
    event.timezone = validated.timezone;
    event.slot_minutes = validated.slot_minutes;
    event.duration_minutes = validated.duration_minutes;
    event.start_date = validated.start_date;
    event.end_date = validated.end_date;
    event.daily_start_time = validated.daily_start_time;
    event.daily_end_time = validated.daily_end_time;
    event.location = validated.location;
    event.meeting_url = validated.meeting_url;
    event.results_visibility = validated.results_visibility;
    event_repo::update(pool, &event).await?;
    Ok(event)
}

pub async fn delete_event(pool: &SqlitePool, host_token: &str) -> ApiResult<()> {
    let event = find_event_by_host_token(pool, host_token).await?;
    event_repo::soft_delete(pool, event.id).await?;
    Ok(())
}

/// Participant counts for a batch of events in one query.
async fn participant_counts(
    pool: &SqlitePool,
    event_ids: &[i64],
) -> ApiResult<std::collections::HashMap<i64, i32>> {
    let mut counts = std::collections::HashMap::new();
    if event_ids.is_empty() {
        return Ok(counts);
    }
    let placeholders = vec!["?"; event_ids.len()].join(",");
    let sql = format!(
        "SELECT event_id, COUNT(*) AS n FROM participants WHERE event_id IN ({placeholders}) GROUP BY event_id"
    );
    let mut query = sqlx::query(&sql);
    for id in event_ids {
        query = query.bind(id);
    }
    let rows = query.fetch_all(pool).await?;
    for row in rows {
        use sqlx::Row;
        counts.insert(row.try_get("event_id")?, row.try_get::<i64, _>("n")? as i32);
    }
    Ok(counts)
}

pub async fn summaries(
    pool: &SqlitePool,
    events: Vec<Event>,
) -> ApiResult<Vec<EventSummaryResponse>> {
    let ids: Vec<i64> = events.iter().map(|e| e.id).collect();
    let counts = participant_counts(pool, &ids).await?;
    Ok(events
        .iter()
        .map(|e| EventSummaryResponse {
            public_id: e.public_id.clone(),
            title: e.title.clone(),
            description: e.description.clone(),
            start_date: Some(timefmt::format_date(e.start_date)),
            end_date: Some(timefmt::format_date(e.end_date)),
            finalized: e.is_finalized(),
            host_token: e.host_token.clone(),
            participant_count: counts.get(&e.id).copied().unwrap_or(0),
            respondent_count: e.respondent_count,
            created_at: e.created_at.map(timefmt::format_instant),
            finalized_at: e.finalized_at.map(timefmt::format_instant),
            deadline: e.deadline.map(timefmt::format_instant),
        })
        .collect())
}

pub async fn get_user_events(
    pool: &SqlitePool,
    user_id: i64,
) -> ApiResult<Vec<EventSummaryResponse>> {
    let events = event_repo::find_by_user_id(pool, user_id).await?;
    summaries(pool, events).await
}

pub async fn lookup_events(
    pool: &SqlitePool,
    host_tokens: &[String],
) -> ApiResult<Vec<EventSummaryResponse>> {
    let events = event_repo::find_by_host_tokens(pool, host_tokens).await?;
    summaries(pool, events).await
}

pub async fn create_event_series(
    pool: &SqlitePool,
    app_url: &str,
    base: &CreateEventRequest,
    dates: &[crate::dto::DateRange],
    user_id: Option<i64>,
) -> ApiResult<Vec<CreateEventResponse>> {
    let series_id = token::generate_public_id();
    let mut out = Vec::new();
    for (i, range) in dates.iter().enumerate() {
        let mut req = base.clone();
        req.title = format!("{} (#{})", base.title, i + 1);
        req.start_date = range.start_date.clone();
        req.end_date = range
            .end_date
            .clone()
            .unwrap_or_else(|| range.start_date.clone());
        let created = create_event(pool, app_url, &req, user_id).await?;
        let mut event = find_event_by_public_id(pool, &created.public_id).await?;
        event.series_id = Some(series_id.clone());
        event.series_index = Some(i as i32);
        event_repo::update(pool, &event).await?;
        out.push(created);
    }
    Ok(out)
}

/// Host results for the suggestion, insight and agent services.
pub async fn host_results(
    pool: &SqlitePool,
    host_token: &str,
) -> ApiResult<crate::service::results::Results> {
    let event = find_event_by_host_token(pool, host_token).await?;
    Ok(results_for_event(pool, &event, true).await?)
}

pub async fn public_results(
    pool: &SqlitePool,
    public_id: &str,
) -> ApiResult<crate::service::results::Results> {
    let event = find_event_by_public_id(pool, public_id).await?;
    if event.results_visibility == ResultsVisibility::HostOnly {
        return Err(ApiError::Forbidden("Results are host-only".into()));
    }
    Ok(results_for_event(pool, &event, false).await?)
}
