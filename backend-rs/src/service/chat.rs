use std::collections::HashSet;

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde_json::{json, Value};
use sqlx::SqlitePool;

use crate::dto::ChatMessageResponse;
use crate::error::ApiResult;
use crate::model::event::Event;
use crate::repository::{misc_repo, participant_repo};
use crate::service::ai::AiService;
use crate::service::{event as event_service, results};
use crate::util::timefmt;

pub const MAX_HISTORY: i64 = 20;

pub const AI_UNAVAILABLE_MESSAGE: &str =
    "AI assistant is currently unavailable. Please check that the API key is configured.";

pub const AI_ERROR_MESSAGE: &str =
    "I'm having trouble connecting to the AI service right now. Please try again in a moment.";

/// One chat turn: save the user message, answer with the event context and the
/// last 20 turns, then save the assistant reply.
pub async fn chat(
    pool: &SqlitePool,
    ai: &AiService,
    host_token: &str,
    user_message: &str,
) -> ApiResult<Value> {
    if !ai.is_available() {
        return Ok(json!({ "role": "assistant", "content": AI_UNAVAILABLE_MESSAGE }));
    }

    let event = event_service::find_event_by_host_token(pool, host_token).await?;
    misc_repo::save_chat_message(pool, event.id, "user", user_message, Utc::now()).await?;

    let context = build_event_context(pool, &event).await?;
    let history = misc_repo::get_chat_history(pool, event.id, MAX_HISTORY).await?;

    let response = ai
        .chat(&context, &history)
        .await
        .unwrap_or_else(|| AI_ERROR_MESSAGE.to_string());

    misc_repo::save_chat_message(pool, event.id, "assistant", &response, Utc::now()).await?;
    Ok(json!({ "role": "assistant", "content": response }))
}

pub async fn history(pool: &SqlitePool, host_token: &str) -> ApiResult<Vec<ChatMessageResponse>> {
    let event = event_service::find_event_by_host_token(pool, host_token).await?;
    let messages = misc_repo::get_chat_history(pool, event.id, MAX_HISTORY).await?;
    Ok(messages
        .into_iter()
        .map(|(role, content)| ChatMessageResponse { role, content })
        .collect())
}

/// Context block handed to the model, formatted like the Java `buildEventContext`.
async fn build_event_context(pool: &SqlitePool, event: &Event) -> anyhow::Result<String> {
    let mut ctx = String::new();
    ctx.push_str(&format!("Event: {}\n", event.title));
    if let Some(description) = &event.description {
        ctx.push_str(&format!("Description: {description}\n"));
    }
    ctx.push_str(&format!(
        "Date range: {} to {}\n",
        timefmt::format_date(event.start_date),
        timefmt::format_date(event.end_date)
    ));
    ctx.push_str(&format!(
        "Time window: {} - {}\n",
        timefmt::format_time(event.daily_start_time),
        timefmt::format_time(event.daily_end_time)
    ));
    ctx.push_str(&format!("Timezone: {}\n", event.timezone));
    ctx.push_str(&format!(
        "Status: {}\n",
        if event.is_finalized() {
            "Finalized"
        } else {
            "Active"
        }
    ));

    if let Some(deadline) = event.deadline {
        ctx.push_str(&format!(
            "Deadline: {}\n",
            friendly_instant(deadline, &event.timezone)
        ));
    }

    let participants = participant_repo::find_by_event_id(pool, event.id).await?;
    ctx.push_str(&format!("\nParticipants ({} total):\n", participants.len()));

    let views = participant_repo::find_all_availability_by_event_id(pool, event.id).await?;
    let respondent_ids: HashSet<i64> = views
        .iter()
        .filter(|view| view.slot_start.is_some())
        .map(|view| view.participant_id)
        .collect();

    for participant in &participants {
        let responded = if respondent_ids.contains(&participant.id) {
            "responded"
        } else {
            "not responded"
        };
        ctx.push_str(&format!("- {} ({responded})\n", participant.display_name));
    }

    if let Ok(results) = results::results_for_event(pool, event, true).await {
        if !results.top_slots.is_empty() {
            ctx.push_str("\nTop slots:\n");
            for (i, slot) in results.top_slots.iter().take(3).enumerate() {
                let start = timefmt::parse_instant(&slot.slot_start_utc)
                    .map(|dt| friendly_instant(dt, &event.timezone))
                    .unwrap_or_else(|_| slot.slot_start_utc.clone());
                ctx.push_str(&format!(
                    "#{}: {} \u{2014} {} yes, {} maybe, {} no",
                    i + 1,
                    start,
                    slot.yes_count,
                    slot.maybe_count,
                    slot.no_count
                ));
                if !slot.can_attend.is_empty() {
                    ctx.push_str(&format!(" (can attend: {})", slot.can_attend.join(", ")));
                }
                ctx.push('\n');
            }
        }
    }

    if event.is_finalized() {
        if let Some(slot) = event.final_slot_start {
            ctx.push_str(&format!(
                "\nFinalized time: {}\n",
                friendly_instant(slot, &event.timezone)
            ));
        }
    }

    Ok(ctx)
}

/// Java `formatInstant`: "EEEE, MMM d 'at' h:mm a" in the event timezone, with
/// the raw instant as the fallback for an unknown timezone.
fn friendly_instant(instant: DateTime<Utc>, timezone: &str) -> String {
    match timezone.parse::<Tz>() {
        Ok(tz) => instant
            .with_timezone(&tz)
            .format("%A, %b %-d at %-I:%M %p")
            .to_string(),
        Err(_) => timefmt::format_instant(instant),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn memory_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite");
        sqlx::query(
            "CREATE TABLE ai_chat_messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                event_id INTEGER NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .expect("chat table");
        pool
    }

    #[tokio::test]
    async fn history_window_keeps_the_latest_20_in_chronological_order() {
        let pool = memory_pool().await;
        let base = Utc::now() - Duration::hours(1);
        for i in 0..25 {
            let role = if i % 2 == 0 { "user" } else { "assistant" };
            misc_repo::save_chat_message(
                &pool,
                1,
                role,
                &format!("m{i}"),
                base + Duration::minutes(i),
            )
            .await
            .unwrap();
        }
        // Another event's turns never leak into the window.
        misc_repo::save_chat_message(&pool, 2, "user", "other", base)
            .await
            .unwrap();

        let history = misc_repo::get_chat_history(&pool, 1, MAX_HISTORY)
            .await
            .unwrap();
        assert_eq!(history.len(), 20);
        // Oldest five fell out; the rest are oldest-first.
        assert_eq!(history.first().unwrap().1, "m5");
        assert_eq!(history.last().unwrap().1, "m24");
        let contents: Vec<&str> = history.iter().map(|(_, c)| c.as_str()).collect();
        let expected: Vec<String> = (5..25).map(|i| format!("m{i}")).collect();
        assert_eq!(
            contents,
            expected.iter().map(String::as_str).collect::<Vec<_>>()
        );
    }

    #[tokio::test]
    async fn unavailable_ai_replies_with_the_java_message_and_stores_nothing() {
        let pool = memory_pool().await;
        let ai = AiService::from_config(&crate::config::Config::for_tests());
        // No key configured: the reply is the unavailable message and nothing is stored.
        let reply = chat(&pool, &ai, "unknown-host", "hi").await.unwrap();
        assert_eq!(reply["content"], AI_UNAVAILABLE_MESSAGE);
        assert!(misc_repo::get_chat_history(&pool, 1, MAX_HISTORY)
            .await
            .unwrap()
            .is_empty());
    }

    #[test]
    fn friendly_instant_matches_the_java_pattern() {
        let instant = timefmt::parse_instant("2026-01-05T14:30:00Z").unwrap();
        assert_eq!(
            friendly_instant(instant, "America/New_York"),
            "Monday, Jan 5 at 9:30 AM"
        );
        assert_eq!(friendly_instant(instant, "UTC"), "Monday, Jan 5 at 2:30 PM");
        // Unknown timezone falls back to Instant.toString().
        assert_eq!(
            friendly_instant(instant, "Not/AZone"),
            "2026-01-05T14:30:00Z"
        );
    }
}
