use crate::dto::SlotSuggestionDto;
use crate::service::results::{Results, SlotResult};

/// `Math.round` in Java: floor(x + 0.5) for positive values.
fn java_round(value: f64) -> i32 {
    (value + 0.5).floor() as i32
}

pub fn confidence_score(slot: &SlotResult, total_participants: i32) -> i32 {
    if total_participants == 0 {
        return 0;
    }
    let raw = slot.percent_of_max as f64
        + slot.yes_count as f64 * 5.0
        + slot.maybe_count as f64 * 2.0
        - slot.no_count as f64 * 10.0;
    java_round(raw).clamp(0, 100)
}

pub fn reasoning(slot: &SlotResult, total_participants: i32, confidence: i32) -> String {
    let available = slot.yes_count + slot.maybe_count + slot.bribe_count;
    let mut out = format!("{available} of {total_participants} can attend");
    if slot.yes_count > 0 {
        out.push_str(&format!(" ({} definitely", slot.yes_count));
        if slot.maybe_count > 0 {
            out.push_str(&format!(", {} probably", slot.maybe_count));
        }
        out.push(')');
    } else if slot.maybe_count > 0 {
        out.push_str(&format!(
            " ({} probably, {} if needed)",
            slot.maybe_count, slot.bribe_count
        ));
    }
    if slot.no_count > 0 {
        out.push_str(&format!(". {} cannot make it", slot.no_count));
    }
    if confidence >= 85 {
        out.push_str(". Strong consensus \u{2014} this is your best bet.");
    } else if confidence >= 60 {
        out.push_str(". Good availability with minor conflicts.");
    } else if confidence >= 40 {
        out.push_str(". Moderate availability \u{2014} some key people may miss it.");
    } else {
        out.push_str(". Low availability \u{2014} consider expanding your date range.");
    }
    out
}

/// Top 3 slots by score, re-ranked by confidence. Stable sort keeps score order on ties.
pub fn suggestions(results: &Results) -> Vec<SlotSuggestionDto> {
    let total = results.participant_count;
    let mut out: Vec<SlotSuggestionDto> = results
        .top_slots
        .iter()
        .take(3)
        .map(|slot| {
            let confidence = confidence_score(slot, total);
            SlotSuggestionDto {
                slot_start_utc: slot.slot_start_utc.clone(),
                score: slot.score,
                percent_of_max: slot.percent_of_max,
                confidence_score: confidence,
                reasoning: reasoning(slot, total, confidence),
                yes_count: slot.yes_count,
                maybe_count: slot.maybe_count,
                bribe_count: slot.bribe_count,
                no_count: slot.no_count,
            }
        })
        .collect();
    out.sort_by(|a, b| b.confidence_score.cmp(&a.confidence_score));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(yes: i32, maybe: i32, bribe: i32, no: i32, percent: i32) -> SlotResult {
        SlotResult {
            slot_start_utc: "2026-01-05T09:00:00Z".into(),
            score: 1.0,
            percent_of_max: percent,
            yes_count: yes,
            maybe_count: maybe,
            bribe_count: bribe,
            no_count: no,
            can_attend: vec![],
            cannot_attend: vec![],
        }
    }

    #[test]
    fn confidence_formula() {
        assert_eq!(confidence_score(&slot(2, 1, 0, 0, 80), 5), 92); // 80+10+2
        assert_eq!(confidence_score(&slot(0, 0, 0, 3, 10), 5), 0); // clamped
        assert_eq!(confidence_score(&slot(3, 0, 0, 0, 100), 0), 0);
    }

    #[test]
    fn reasoning_strings_match_the_java_build() {
        let s = slot(2, 1, 0, 1, 80);
        assert_eq!(
            reasoning(&s, 5, 92),
            "3 of 5 can attend (2 definitely, 1 probably). 1 cannot make it. Strong consensus \u{2014} this is your best bet."
        );
        let s = slot(0, 2, 1, 0, 30);
        assert_eq!(
            reasoning(&s, 4, 35),
            "3 of 4 can attend (2 probably, 1 if needed). Low availability \u{2014} consider expanding your date range."
        );
    }
}
