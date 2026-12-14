use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use crate::dto::InsightDto;
use crate::error::ApiResult;
use crate::model::event::Event;
use crate::repository::event_repo;
use crate::service::results::{self, Results};

pub const LOW_RESPONSE: &str = "LOW_RESPONSE";
pub const READY_TO_FINALIZE: &str = "READY_TO_FINALIZE";
pub const APPROACHING_DEADLINE: &str = "APPROACHING_DEADLINE";
pub const STALE_EVENT: &str = "STALE_EVENT";
pub const CROSS_EVENT_CONFLICT: &str = "CROSS_EVENT_CONFLICT";

fn insight(
    event: &Event,
    kind: &str,
    severity: &str,
    title: &str,
    message: String,
    action_label: &str,
) -> InsightDto {
    InsightDto {
        insight_type: kind.to_string(),
        severity: severity.to_string(),
        title: title.to_string(),
        message,
        host_token: event.host_token.clone(),
        public_id: event.public_id.clone(),
        action_label: action_label.to_string(),
        action_url: format!("/host/{}", event.host_token),
    }
}

/// Pure rule engine with the Java thresholds and messages. `now` is injected so
/// the boundary cases are testable.
pub fn generate_insights(
    events: &[Event],
    results_by_event: &HashMap<i64, Results>,
    now: DateTime<Utc>,
) -> Vec<InsightDto> {
    let mut insights = Vec::new();
    for event in events {
        if event.is_finalized() || event.is_deleted() {
            continue;
        }
        insights.extend(event_insights(event, results_by_event.get(&event.id), now));
    }
    insights.extend(detect_cross_event_conflicts(events, results_by_event));
    insights
}

fn event_insights(event: &Event, results: Option<&Results>, now: DateTime<Utc>) -> Vec<InsightDto> {
    let mut insights = Vec::new();

    // Low response rate
    if let Some(created_at) = event.created_at {
        let hours = (now - created_at).num_hours();
        if event.respondent_count == 0 && hours > 24 {
            insights.push(insight(
                event,
                LOW_RESPONSE,
                "warning",
                "No responses yet",
                format!(
                    "'{}' has been open for over 24 hours with no responses. Consider nudging participants.",
                    event.title
                ),
                "Nudge participants",
            ));
        } else if event.respondent_count > 0 && event.respondent_count < 3 && hours > 48 {
            insights.push(insight(
                event,
                LOW_RESPONSE,
                "info",
                "Low response rate",
                format!(
                    "Only {} people have responded to '{}'. Sending a reminder might help.",
                    event.respondent_count, event.title
                ),
                "Send reminder",
            ));
        }
    }

    // Approaching deadline
    if let Some(deadline) = event.deadline {
        let hours = (deadline - now).num_hours();
        if hours > 0 && hours < 24 {
            insights.push(insight(
                event,
                APPROACHING_DEADLINE,
                "warning",
                "Deadline approaching",
                format!(
                    "'{}' deadline is in {} hours. {} people have responded so far.",
                    event.title, hours, event.respondent_count
                ),
                "Review responses",
            ));
        }
    }

    // Ready to finalize (strong consensus)
    if event.respondent_count >= 2 {
        if let Some(best) = results.and_then(|r| r.top_slots.first()) {
            if best.percent_of_max >= 80 && best.yes_count >= 2 && best.no_count == 0 {
                insights.push(insight(
                    event,
                    READY_TO_FINALIZE,
                    "success",
                    "Strong consensus found",
                    format!(
                        "'{}' has strong agreement \u{2014} {} people marked 'definitely' for the top slot with no conflicts. Ready to finalize!",
                        event.title, best.yes_count
                    ),
                    "Finalize now",
                ));
            }
        }
    }

    // Stale event
    if let Some(created_at) = event.created_at {
        if event.respondent_count == 0 && (now - created_at).num_days() > 7 {
            insights.push(insight(
                event,
                STALE_EVENT,
                "info",
                "Event appears stale",
                format!(
                    "'{}' was created over a week ago with no responses. Consider deleting it or re-sharing the link.",
                    event.title
                ),
                "View event",
            ));
        }
    }

    insights
}

/// One insight per overlapping event pair. The Java nested loop could emit the
/// same pair several times when more than one of their top slots matched.
pub fn detect_cross_event_conflicts(
    events: &[Event],
    results_by_event: &HashMap<i64, Results>,
) -> Vec<InsightDto> {
    let active: Vec<&Event> = events
        .iter()
        .filter(|e| !e.is_finalized() && !e.is_deleted() && e.respondent_count > 0)
        .collect();
    if active.len() < 2 {
        return Vec::new();
    }

    let event_slots: Vec<(&Event, Vec<String>)> = active
        .into_iter()
        .filter_map(|event| {
            let results = results_by_event.get(&event.id)?;
            if results.top_slots.is_empty() {
                return None;
            }
            let starts = results
                .top_slots
                .iter()
                .take(3)
                .map(|slot| slot.slot_start_utc.clone())
                .collect();
            Some((event, starts))
        })
        .collect();

    let mut conflicts = Vec::new();
    for i in 0..event_slots.len() {
        for j in i + 1..event_slots.len() {
            let (first, first_slots) = &event_slots[i];
            let (second, second_slots) = &event_slots[j];
            let overlaps = first_slots.iter().any(|start| second_slots.contains(start));
            if overlaps {
                conflicts.push(insight(
                    first,
                    CROSS_EVENT_CONFLICT,
                    "warning",
                    "Potential scheduling conflict",
                    format!(
                        "Top slots for '{}' and '{}' overlap at the same time. Consider this when finalizing.",
                        first.title, second.title
                    ),
                    "Review",
                ));
            }
        }
    }
    conflicts
}

pub async fn generate_for_host_tokens(
    pool: &SqlitePool,
    host_tokens: &[String],
) -> ApiResult<Vec<InsightDto>> {
    let events = event_repo::find_by_host_tokens(pool, host_tokens).await?;
    let mut results_by_event = HashMap::new();
    for event in &events {
        if event.is_finalized() || event.is_deleted() || event.respondent_count == 0 {
            continue;
        }
        match results::results_for_event(pool, event, true).await {
            Ok(results) => {
                results_by_event.insert(event.id, results);
            }
            Err(e) => tracing::warn!("skipping results for event {}: {e}", event.id),
        }
    }
    Ok(generate_insights(&events, &results_by_event, Utc::now()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::results::SlotResult;
    use crate::util::timefmt;
    use chrono::Duration;

    fn now() -> DateTime<Utc> {
        timefmt::parse_instant("2026-01-10T12:00:00Z").unwrap()
    }

    fn event(id: i64, title: &str, respondents: i32) -> Event {
        Event {
            id,
            public_id: format!("pub{id}"),
            host_token: format!("host{id}"),
            title: title.to_string(),
            respondent_count: respondents,
            created_at: Some(now()),
            ..Default::default()
        }
    }

    fn slot(start: &str, percent: i32, yes: i32, no: i32) -> SlotResult {
        SlotResult {
            slot_start_utc: start.to_string(),
            score: yes as f64,
            percent_of_max: percent,
            yes_count: yes,
            maybe_count: 0,
            bribe_count: 0,
            no_count: no,
            can_attend: Vec::new(),
            cannot_attend: Vec::new(),
        }
    }

    fn results(slots: Vec<SlotResult>) -> Results {
        Results {
            public_id: "pub".into(),
            timezone: "UTC".into(),
            participant_count: 3,
            respondent_count: 3,
            final_selection: None,
            participant_details_visible: true,
            top_slots: slots,
        }
    }

    fn kinds(insights: &[InsightDto]) -> Vec<&str> {
        insights.iter().map(|i| i.insight_type.as_str()).collect()
    }

    #[test]
    fn low_response_thresholds() {
        // Exactly 24 hours is not "over 24 hours".
        let mut e = event(1, "Dinner", 0);
        e.created_at = Some(now() - Duration::hours(24));
        assert!(event_insights(&e, None, now()).is_empty());

        e.created_at = Some(now() - Duration::hours(25));
        let insights = event_insights(&e, None, now());
        assert_eq!(kinds(&insights), vec![LOW_RESPONSE]);
        assert_eq!(insights[0].severity, "warning");
        assert_eq!(insights[0].title, "No responses yet");
        assert_eq!(insights[0].action_label, "Nudge participants");
        assert_eq!(insights[0].action_url, "/host/host1");

        // 1-2 respondents only warn after 48 hours.
        let mut e = event(2, "Lunch", 2);
        e.created_at = Some(now() - Duration::hours(48));
        assert!(event_insights(&e, None, now()).is_empty());
        e.created_at = Some(now() - Duration::hours(49));
        let insights = event_insights(&e, None, now());
        assert_eq!(kinds(&insights), vec![LOW_RESPONSE]);
        assert_eq!(insights[0].severity, "info");
        assert_eq!(
            insights[0].message,
            "Only 2 people have responded to 'Lunch'. Sending a reminder might help."
        );
    }

    #[test]
    fn approaching_deadline_window_is_open_on_both_ends() {
        let mut e = event(1, "Dinner", 2);
        e.deadline = Some(now() + Duration::hours(24));
        assert!(event_insights(&e, None, now()).is_empty());

        e.deadline = Some(now() + Duration::hours(23));
        let insights = event_insights(&e, None, now());
        assert_eq!(kinds(&insights), vec![APPROACHING_DEADLINE]);
        assert_eq!(
            insights[0].message,
            "'Dinner' deadline is in 23 hours. 2 people have responded so far."
        );

        e.deadline = Some(now() - Duration::hours(1));
        assert!(event_insights(&e, None, now()).is_empty());
    }

    #[test]
    fn ready_to_finalize_needs_consensus_without_conflicts() {
        let mut e = event(1, "Dinner", 2);

        let strong = results(vec![slot("2026-01-11T18:00:00Z", 80, 2, 0)]);
        let insights = event_insights(&e, Some(&strong), now());
        assert_eq!(kinds(&insights), vec![READY_TO_FINALIZE]);
        assert_eq!(insights[0].severity, "success");
        assert_eq!(insights[0].action_label, "Finalize now");
        assert!(insights[0].message.contains("2 people marked 'definitely'"));

        // Below 80 percent, a single yes, or any no suppresses the insight.
        for weak in [
            results(vec![slot("2026-01-11T18:00:00Z", 79, 2, 0)]),
            results(vec![slot("2026-01-11T18:00:00Z", 80, 1, 0)]),
            results(vec![slot("2026-01-11T18:00:00Z", 80, 2, 1)]),
        ] {
            assert!(event_insights(&e, Some(&weak), now()).is_empty());
        }

        // A single respondent is never enough.
        e.respondent_count = 1;
        assert!(event_insights(&e, Some(&strong), now()).is_empty());
    }

    #[test]
    fn stale_event_after_a_full_week() {
        let mut e = event(1, "Old", 0);
        e.created_at = Some(now() - Duration::days(7));
        assert!(!kinds(&event_insights(&e, None, now())).contains(&STALE_EVENT));

        e.created_at = Some(now() - Duration::days(8));
        let insights = event_insights(&e, None, now());
        // The 24-hour rule fires too, exactly like the Java service.
        assert_eq!(kinds(&insights), vec![LOW_RESPONSE, STALE_EVENT]);
        assert_eq!(insights[1].title, "Event appears stale");
        assert_eq!(insights[1].action_label, "View event");
    }

    #[test]
    fn finalized_and_deleted_events_are_skipped() {
        let mut e = event(1, "Done", 3);
        e.final_slot_start = Some(now());
        let mut map = HashMap::new();
        map.insert(1, results(vec![slot("2026-01-11T18:00:00Z", 100, 3, 0)]));
        assert!(generate_insights(&[e], &map, now()).is_empty());

        let mut deleted = event(2, "Gone", 3);
        deleted.deleted_at = Some(now());
        assert!(generate_insights(&[deleted], &map, now()).is_empty());
    }

    #[test]
    fn cross_event_conflicts_emit_one_insight_per_pair() {
        let first = event(1, "Dinner", 1);
        let second = event(2, "Lunch", 1);
        let mut map = HashMap::new();
        // Both top slots of each event overlap the other's: the Java loop
        // produced several copies of the same pair.
        map.insert(
            1,
            results(vec![
                slot("2026-01-11T09:00:00Z", 50, 1, 0),
                slot("2026-01-11T10:00:00Z", 40, 1, 0),
            ]),
        );
        map.insert(
            2,
            results(vec![
                slot("2026-01-11T10:00:00Z", 50, 1, 0),
                slot("2026-01-11T09:00:00Z", 40, 1, 0),
            ]),
        );

        let insights = generate_insights(&[first, second], &map, now());
        let conflicts: Vec<&InsightDto> = insights
            .iter()
            .filter(|i| i.insight_type == CROSS_EVENT_CONFLICT)
            .collect();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].severity, "warning");
        assert_eq!(conflicts[0].action_label, "Review");
        assert_eq!(conflicts[0].host_token, "host1");
        assert_eq!(conflicts[0].action_url, "/host/host1");
        assert_eq!(
            conflicts[0].message,
            "Top slots for 'Dinner' and 'Lunch' overlap at the same time. Consider this when finalizing."
        );
    }

    #[test]
    fn cross_event_conflicts_count_each_overlapping_pair_once() {
        let events = vec![event(1, "A", 1), event(2, "B", 1), event(3, "C", 1)];
        let mut map = HashMap::new();
        for id in 1..=3 {
            map.insert(id, results(vec![slot("2026-01-11T09:00:00Z", 50, 1, 0)]));
        }
        let conflicts = detect_cross_event_conflicts(&events, &map);
        assert_eq!(conflicts.len(), 3); // A-B, A-C, B-C

        // No respondents or no results: nothing to compare.
        let quiet = vec![event(1, "A", 0), event(2, "B", 0)];
        assert!(detect_cross_event_conflicts(&quiet, &map).is_empty());
        assert!(detect_cross_event_conflicts(&events, &HashMap::new()).is_empty());
    }

    #[test]
    fn non_overlapping_slots_produce_no_conflict() {
        let events = vec![event(1, "A", 1), event(2, "B", 1)];
        let mut map = HashMap::new();
        map.insert(1, results(vec![slot("2026-01-11T09:00:00Z", 50, 1, 0)]));
        map.insert(2, results(vec![slot("2026-01-11T10:00:00Z", 50, 1, 0)]));
        assert!(detect_cross_event_conflicts(&events, &map).is_empty());
    }
}
