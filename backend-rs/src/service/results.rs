use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use crate::model::event::Event;
use crate::model::participant::ParticipantAvailabilityView;
use crate::repository::participant_repo;
use crate::util::timefmt;

#[derive(Clone, Debug)]
pub struct FinalSelection {
    pub slot_start_utc: String,
    pub finalized_at: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SlotResult {
    pub slot_start_utc: String,
    pub score: f64,
    pub percent_of_max: i32,
    pub yes_count: i32,
    pub maybe_count: i32,
    pub bribe_count: i32,
    pub no_count: i32,
    pub can_attend: Vec<String>,
    pub cannot_attend: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Results {
    pub public_id: String,
    pub timezone: String,
    pub participant_count: i32,
    pub respondent_count: i32,
    pub final_selection: Option<FinalSelection>,
    pub participant_details_visible: bool,
    pub top_slots: Vec<SlotResult>,
}

const TOP_SLOTS: usize = 5;

/// Rounds an exact rational `num/den` (both non-negative) half-up to an integer,
/// matching `BigDecimal.divide(den, 0, HALF_UP)`.
pub fn div_half_up(num: i64, den: i64) -> i64 {
    if den <= 0 {
        return 0;
    }
    let q = num / den;
    let r = num % den;
    if r * 2 >= den {
        q + 1
    } else {
        q
    }
}

/// `BigDecimal.setScale(1, HALF_UP)` on a value expressed in hundredths,
/// returned as tenths.
pub fn tenths_half_up(hundredths: i64) -> i64 {
    (hundredths + 5) / 10
}

#[derive(Default)]
struct SlotAccumulator {
    score_hundredths: i64,
    yes: i32,
    maybe: i32,
    bribe: i32,
    no: i32,
    can_attend: Vec<String>,
    cannot_attend: Vec<String>,
}

pub fn build_results(
    event: &Event,
    rows: Vec<ParticipantAvailabilityView>,
    participant_details_visible: bool,
) -> Results {
    let mut slots: BTreeMap<DateTime<Utc>, SlotAccumulator> = BTreeMap::new();
    let mut participant_names: BTreeMap<i64, String> = BTreeMap::new();

    for row in rows {
        participant_names.insert(row.participant_id, row.display_name.clone());
        let (Some(slot_start), Some(weight)) = (row.slot_start, row.weight_hundredths) else {
            continue;
        };
        let acc = slots.entry(slot_start).or_default();
        acc.score_hundredths += weight;
        match weight {
            100 => {
                acc.yes += 1;
                acc.can_attend.push(row.display_name);
            }
            60 => {
                acc.maybe += 1;
                acc.can_attend.push(row.display_name);
            }
            30 => {
                acc.bribe += 1;
                acc.can_attend.push(row.display_name);
            }
            _ => {
                acc.no += 1;
                acc.cannot_attend.push(row.display_name);
            }
        }
    }

    let max_score = participant_names.len() as i64;

    let mut ranked: Vec<(DateTime<Utc>, SlotAccumulator)> = slots.into_iter().collect();
    // Score descending; ties break chronologically. The Java HashMap gave ties
    // no stable order at all.
    ranked.sort_by(|a, b| {
        b.1.score_hundredths
            .cmp(&a.1.score_hundredths)
            .then_with(|| a.0.cmp(&b.0))
    });
    ranked.truncate(TOP_SLOTS);

    let top_slots = ranked
        .into_iter()
        .map(|(slot_start, mut acc)| {
            acc.can_attend.sort();
            acc.cannot_attend.sort();
            SlotResult {
                slot_start_utc: timefmt::format_instant(slot_start),
                score: tenths_half_up(acc.score_hundredths) as f64 / 10.0,
                percent_of_max: div_half_up(acc.score_hundredths, max_score) as i32,
                yes_count: acc.yes,
                maybe_count: acc.maybe,
                bribe_count: acc.bribe,
                no_count: acc.no,
                can_attend: if participant_details_visible {
                    acc.can_attend
                } else {
                    Vec::new()
                },
                cannot_attend: if participant_details_visible {
                    acc.cannot_attend
                } else {
                    Vec::new()
                },
            }
        })
        .collect();

    Results {
        public_id: event.public_id.clone(),
        timezone: event.timezone.clone(),
        participant_count: participant_names.len() as i32,
        respondent_count: event.respondent_count,
        final_selection: event.final_slot_start.map(|slot| FinalSelection {
            slot_start_utc: timefmt::format_instant(slot),
            finalized_at: event.finalized_at.map(timefmt::format_instant),
        }),
        participant_details_visible,
        top_slots,
    }
}

pub async fn results_for_event(
    pool: &SqlitePool,
    event: &Event,
    details: bool,
) -> anyhow::Result<Results> {
    let rows = participant_repo::find_all_availability_by_event_id(pool, event.id).await?;
    Ok(build_results(event, rows, details))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::participant::ParticipantAvailabilityView;

    fn view(
        pid: i64,
        name: &str,
        slot: Option<&str>,
        weight: Option<i64>,
    ) -> ParticipantAvailabilityView {
        ParticipantAvailabilityView {
            participant_id: pid,
            display_name: name.to_string(),
            email: None,
            slot_start: slot.map(|s| timefmt::parse_instant(s).unwrap()),
            weight_hundredths: weight,
        }
    }

    fn event() -> Event {
        Event {
            id: 1,
            public_id: "pub".into(),
            timezone: "UTC".into(),
            respondent_count: 3,
            ..Default::default()
        }
    }

    #[test]
    fn percent_rounds_half_up_like_bigdecimal() {
        // 2 participants, score 1.0 -> 50 exactly.
        assert_eq!(div_half_up(100, 2), 50);
        // 3 participants, score 1.0 -> 33.33 -> 33.
        assert_eq!(div_half_up(100, 3), 33);
        // 3 participants, score 2.0 -> 66.67 -> 67.
        assert_eq!(div_half_up(200, 3), 67);
        // exact half: 1/2 -> 1 (HALF_UP).
        assert_eq!(div_half_up(1, 2), 1);
        // 0.5 rounds up, 0.49 does not.
        assert_eq!(div_half_up(50, 100), 1);
        assert_eq!(div_half_up(49, 100), 0);
    }

    #[test]
    fn score_display_rounds_half_up_to_one_decimal() {
        assert_eq!(tenths_half_up(124), 12); // 1.24 -> 1.2
        assert_eq!(tenths_half_up(125), 13); // 1.25 -> 1.3
        assert_eq!(tenths_half_up(130), 13); // 1.30 -> 1.3
        assert_eq!(tenths_half_up(99), 10); // 0.99 -> 1.0
    }

    #[test]
    fn buckets_match_exact_weights() {
        let rows = vec![
            view(1, "Ada", Some("2026-01-05T09:00:00Z"), Some(100)),
            view(2, "Bob", Some("2026-01-05T09:00:00Z"), Some(60)),
            view(3, "Cyd", Some("2026-01-05T09:00:00Z"), Some(30)),
            view(4, "Dee", Some("2026-01-05T09:00:00Z"), Some(0)),
        ];
        let results = build_results(&event(), rows, true);
        let slot = &results.top_slots[0];
        assert_eq!(slot.yes_count, 1);
        assert_eq!(slot.maybe_count, 1);
        assert_eq!(slot.bribe_count, 1);
        assert_eq!(slot.no_count, 1);
        assert_eq!(slot.score, 1.9);
        assert_eq!(slot.percent_of_max, 48); // 190/4 = 47.5 -> 48
        assert_eq!(slot.can_attend, vec!["Ada", "Bob", "Cyd"]);
        assert_eq!(slot.cannot_attend, vec!["Dee"]);
    }

    #[test]
    fn ranking_is_score_desc_then_time_asc_and_limited_to_five() {
        let mut rows = Vec::new();
        for (i, minute) in [5, 1, 3, 2, 4, 0].iter().enumerate() {
            rows.push(view(
                i as i64 + 1,
                &format!("P{i}"),
                Some(&format!("2026-01-05T09:{minute:02}:00Z")),
                Some(100),
            ));
        }
        // Give the 10:00 slot a higher score with two voters.
        rows.push(view(99, "High", Some("2026-01-05T10:00:00Z"), Some(100)));
        rows.push(view(98, "Higher", Some("2026-01-05T10:00:00Z"), Some(100)));
        let results = build_results(&event(), rows, false);
        assert_eq!(results.top_slots.len(), 5);
        assert_eq!(results.top_slots[0].slot_start_utc, "2026-01-05T10:00:00Z");
        assert_eq!(results.top_slots[1].slot_start_utc, "2026-01-05T09:00:00Z");
        assert_eq!(results.top_slots[2].slot_start_utc, "2026-01-05T09:01:00Z");
        assert!(results.top_slots[1].can_attend.is_empty());
    }

    #[test]
    fn participant_count_includes_people_without_availability() {
        let rows = vec![
            view(1, "Ada", Some("2026-01-05T09:00:00Z"), Some(100)),
            view(2, "Bob", None, None),
        ];
        let results = build_results(&event(), rows, false);
        assert_eq!(results.participant_count, 2);
        assert_eq!(results.top_slots[0].percent_of_max, 50);
    }
}
