use chrono::{Duration, Utc};
use serde_json::{json, Value};
use sqlx::SqlitePool;

use crate::config::Config;
use crate::dto::AgentActionResponse;
use crate::error::ApiResult;
use crate::model::event::Event;
use crate::repository::{event_repo, misc_repo, participant_repo};
use crate::service::ai::AiService;
use crate::service::event as event_service;
use crate::service::reminder;
use crate::util::timefmt;

pub const MIN_ACTION_INTERVAL_HOURS: i64 = 6;

pub async fn process_agent_enabled_events(
    pool: &SqlitePool,
    ai: &AiService,
    config: &Config,
) -> anyhow::Result<()> {
    if !ai.is_available() {
        return Ok(());
    }
    let events = event_repo::find_agent_enabled(pool).await?;
    for event in events {
        if let Err(e) = process_event(pool, ai, config, &event).await {
            tracing::warn!("agent processing failed for {}: {e}", event.public_id);
        }
    }
    Ok(())
}

async fn process_event(
    pool: &SqlitePool,
    ai: &AiService,
    config: &Config,
    event: &Event,
) -> anyhow::Result<()> {
    if let Some(last) = misc_repo::last_agent_action_time(pool, event.id).await? {
        if Utc::now() - last < Duration::hours(MIN_ACTION_INTERVAL_HOURS) {
            return Ok(());
        }
    }
    let state = build_event_state(pool, event).await?;
    let decision = ai.agent_decide(&state).await;
    let action = decision
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("none")
        .to_string();
    let reason = decision
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let result = execute_action(pool, config, event, &action, &decision).await;
    // "none" decisions are logged too, so they consume the 6 hour budget
    // instead of re-asking the model every 5 minutes.
    let status = if action == "none" {
        "skipped"
    } else {
        "completed"
    };
    let payload = json!({ "action": action, "reason": reason, "decision": decision }).to_string();
    misc_repo::insert_agent_action(
        pool,
        event.id,
        &action,
        status,
        &payload,
        &result,
        Utc::now(),
    )
    .await?;
    tracing::info!(
        "agent executed '{action}' for {}: {result}",
        event.public_id
    );
    Ok(())
}

async fn execute_action(
    pool: &SqlitePool,
    config: &Config,
    event: &Event,
    action: &str,
    decision: &Value,
) -> String {
    let message = decision
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("");
    match action {
        "send_reminder" => match reminder::nudge_event(pool, config, event).await {
            Ok(sent) => format!("Sent {sent} reminders to non-respondents"),
            Err(e) => format!("Reminder send failed: {e}"),
        },
        "suggest_finalize" => format!("Suggested finalization to host. {message}"),
        "status_update" => format!("Status update generated. {message}"),
        "stuck_alert" => format!("Stuck alert generated. {message}"),
        "none" => "No action needed".to_string(),
        other => format!("Unknown action: {other}"),
    }
}

pub async fn build_event_state(pool: &SqlitePool, event: &Event) -> anyhow::Result<Value> {
    let now = Utc::now();
    let participants = participant_repo::find_by_event_id(pool, event.id).await?;
    let respondents = reminder::respondent_ids(pool, event.id).await?;
    let non_respondents: Vec<&str> = participants
        .iter()
        .filter(|p| !respondents.contains(&p.id))
        .map(|p| p.display_name.as_str())
        .collect();

    let mut state = json!({
        "title": event.title,
        "createdAt": event.created_at.map(timefmt::format_instant),
        "respondentCount": event.respondent_count,
        "isFinalized": event.is_finalized(),
        "hoursOld": event.created_at.map(|c| (now - c).num_hours()).unwrap_or(0),
        "totalParticipants": participants.len(),
        "nonRespondents": non_respondents,
    });
    if let Some(deadline) = event.deadline {
        state["hoursToDeadline"] = json!((deadline - now).num_hours());
    }
    if let Ok(results) = event_service::host_results(pool, &event.host_token).await {
        if let Some(best) = results.top_slots.first() {
            state["bestSlotYesCount"] = json!(best.yes_count);
            state["bestSlotNoCount"] = json!(best.no_count);
            state["bestSlotPercentOfMax"] = json!(best.percent_of_max);
        }
    }
    Ok(state)
}

pub async fn get_agent_actions(
    pool: &SqlitePool,
    host_token: &str,
    limit: i64,
) -> ApiResult<Vec<AgentActionResponse>> {
    let event = event_service::find_event_by_host_token(pool, host_token).await?;
    let actions = misc_repo::find_agent_actions(pool, event.id, limit).await?;
    Ok(actions
        .into_iter()
        .map(|a| AgentActionResponse {
            id: a.id,
            action_type: a.action_type,
            status: a.status,
            payload: a.payload,
            result: a.result,
            created_at: timefmt::format_instant(a.created_at),
            executed_at: a.executed_at.map(timefmt::format_instant),
        })
        .collect())
}
