use std::collections::HashSet;

use sqlx::SqlitePool;

use crate::config::Config;
use crate::model::event::Event;
use crate::repository::{event_repo, participant_repo};
use crate::service::{email, event as event_service, results};

pub async fn respondent_ids(pool: &SqlitePool, event_id: i64) -> anyhow::Result<HashSet<i64>> {
    let rows = participant_repo::find_all_availability_by_event_id(pool, event_id).await?;
    Ok(rows
        .into_iter()
        .filter(|row| row.slot_start.is_some())
        .map(|row| row.participant_id)
        .collect())
}

/// Emails every non-respondent. Returns how many sends succeeded.
pub async fn nudge_event(
    pool: &SqlitePool,
    config: &Config,
    event: &Event,
) -> anyhow::Result<usize> {
    let respondents = respondent_ids(pool, event.id).await?;
    let participants = participant_repo::find_by_event_id(pool, event.id).await?;
    let mut sent = 0;
    for participant in participants.iter().filter(|p| !respondents.contains(&p.id)) {
        match email::send_reminder(config, event, participant).await {
            Ok(()) => sent += 1,
            Err(e) => tracing::warn!("reminder to {} failed: {e}", participant.display_name),
        }
    }
    Ok(sent)
}

pub async fn remind_non_respondents(pool: &SqlitePool, config: &Config) -> anyhow::Result<()> {
    let events = event_repo::find_events_with_upcoming_deadlines(pool, 24).await?;
    for event in events {
        match nudge_event(pool, config, &event).await {
            Ok(reminded) if reminded > 0 => {
                event_repo::mark_reminder_sent(pool, event.id).await?;
                tracing::info!("reminded {reminded} participants for {}", event.public_id);
            }
            Ok(_) => {}
            Err(e) => tracing::warn!("reminder job for {} failed: {e}", event.public_id),
        }
    }
    Ok(())
}

pub async fn auto_finalize_events(pool: &SqlitePool) -> anyhow::Result<()> {
    let events = event_repo::find_events_past_deadline(pool).await?;
    for event in events {
        let Ok(results) = results::results_for_event(pool, &event, true).await else {
            continue;
        };
        let Some(best) = results.top_slots.first() else {
            continue;
        };
        match event_service::finalize_event(
            pool,
            &event.public_id,
            &event.host_token,
            &best.slot_start_utc,
        )
        .await
        {
            Ok(_) => tracing::info!(
                "auto-finalized {} at {}",
                event.public_id,
                best.slot_start_utc
            ),
            Err(e) => tracing::warn!("auto-finalize {} failed: {e}", event.public_id),
        }
    }
    Ok(())
}
