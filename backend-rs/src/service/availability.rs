use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use crate::dto::{
    AvailabilityItemDto, JoinParticipantRequest, JoinParticipantResponse,
    ParticipantAvailabilityResponse, PutAvailabilityRequest,
};
use crate::error::{ApiError, ApiResult};
use crate::model::participant::Participant;
use crate::repository::participant_repo;
use crate::service::event::find_event_by_public_id;
use crate::util::{slots, timefmt, token};

fn participant_link(app_url: &str, public_id: &str, participant_token: &str) -> String {
    format!("{app_url}/e/{public_id}?token={participant_token}")
}

/// Joins or re-joins by email. Returns the participant and whether it already existed.
pub async fn join_participant(
    pool: &SqlitePool,
    app_url: &str,
    public_id: &str,
    req: &JoinParticipantRequest,
) -> ApiResult<(JoinParticipantResponse, Participant)> {
    let event = find_event_by_public_id(pool, public_id).await?;
    if event.is_finalized() {
        return Err(ApiError::Conflict("Event is finalized".into()));
    }
    let display_name = req.display_name.trim();
    if display_name.is_empty() {
        return Err(ApiError::Validation("displayName is required".into()));
    }
    let email = req
        .email
        .as_ref()
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty());

    if let Some(email) = &email {
        if let Some(existing) =
            participant_repo::find_by_event_id_and_email(pool, event.id, email).await?
        {
            let response = JoinParticipantResponse {
                participant_link: participant_link(app_url, public_id, &existing.token),
                participant_token: existing.token.clone(),
                existing_participant: true,
            };
            return Ok((response, existing));
        }
    }

    let mut participant = Participant {
        event_id: event.id,
        token: token::generate_participant_token(),
        display_name: display_name.to_string(),
        email,
        created_at: Some(Utc::now()),
        ..Default::default()
    };
    participant_repo::insert(pool, &mut participant).await?;
    let response = JoinParticipantResponse {
        participant_link: participant_link(app_url, public_id, &participant.token),
        participant_token: participant.token.clone(),
        existing_participant: false,
    };
    Ok((response, participant))
}

async fn participant_for_event(
    pool: &SqlitePool,
    event_id: i64,
    token: &str,
) -> ApiResult<Participant> {
    let participant = participant_repo::find_by_token(pool, token)
        .await?
        .ok_or_else(|| ApiError::NotFound("Participant not found".into()))?;
    if participant.event_id != event_id {
        return Err(ApiError::NotFound(
            "Participant not found for this event".into(),
        ));
    }
    Ok(participant)
}

pub async fn get_participant_availability(
    pool: &SqlitePool,
    public_id: &str,
    token: &str,
) -> ApiResult<ParticipantAvailabilityResponse> {
    let event = find_event_by_public_id(pool, public_id).await?;
    let participant = participant_for_event(pool, event.id, token).await?;
    let items = participant_repo::find_items_by_participant_id(pool, participant.id).await?;
    Ok(ParticipantAvailabilityResponse {
        display_name: participant.display_name,
        email: participant.email,
        items: items
            .into_iter()
            .map(|item| AvailabilityItemDto {
                slot_start_utc: timefmt::format_instant(item.slot_start),
                weight: item.weight(),
            })
            .collect(),
    })
}

/// Invalid slots and weights are dropped silently, matching the Java behavior.
/// Duplicate slots keep the last value instead of aborting on the unique constraint.
pub async fn put_participant_availability(
    pool: &SqlitePool,
    public_id: &str,
    token: &str,
    req: &PutAvailabilityRequest,
) -> ApiResult<()> {
    let event = find_event_by_public_id(pool, public_id).await?;
    if event.is_finalized() {
        return Err(ApiError::Conflict("Event is finalized".into()));
    }
    let participant = participant_for_event(pool, event.id, token).await?;

    let valid: std::collections::HashSet<DateTime<Utc>> = slots::generate_slots_utc(
        event.start_date,
        event.end_date,
        event.daily_start_time,
        event.daily_end_time,
        event.slot_minutes as i64,
        &event.timezone,
    )
    .map_err(ApiError::Internal)?
    .into_iter()
    .collect();

    let mut accepted: BTreeMap<DateTime<Utc>, i64> = BTreeMap::new();
    for item in &req.items {
        let Ok(slot_start) = timefmt::parse_instant(&item.slot_start_utc) else {
            continue;
        };
        if !valid.contains(&slot_start) {
            continue;
        }
        if !(0.0..=1.0).contains(&item.weight) {
            continue;
        }
        let hundredths = (item.weight * 100.0).round() as i64;
        accepted.insert(slot_start, hundredths);
    }

    let has_existing = !participant_repo::find_items_by_participant_id(pool, participant.id)
        .await?
        .is_empty();
    participant_repo::delete_items_by_participant_id(pool, participant.id).await?;
    let items: Vec<(DateTime<Utc>, i64)> = accepted.into_iter().collect();
    participant_repo::upsert_items(pool, participant.id, &items).await?;
    if !has_existing && !items.is_empty() {
        crate::repository::event_repo::increment_respondent_count(pool, event.id).await?;
    }
    Ok(())
}
