use chrono::{
    DateTime, Duration, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Utc,
};
use chrono_tz::Tz;

/// Port of `SlotGenerator.generateSlotsUtc`.
///
/// The daily window is local wall time in the event timezone, resolved with
/// Java's `ZonedDateTime.atZone` rules (gap shifts forward, overlap keeps the
/// earlier offset). The step itself is absolute time, exactly like
/// `ZonedDateTime.plusMinutes`.
pub fn generate_slots_utc(
    start_date: NaiveDate,
    end_date: NaiveDate,
    daily_start: NaiveTime,
    daily_end: NaiveTime,
    slot_minutes: i64,
    timezone: &str,
) -> anyhow::Result<Vec<DateTime<Utc>>> {
    let tz: Tz = timezone
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid timezone"))?;
    if slot_minutes <= 0 {
        anyhow::bail!("slotMinutes must be positive");
    }
    let slot = Duration::minutes(slot_minutes);
    let mut slots = Vec::new();
    let mut date = start_date;
    while date <= end_date {
        let start = resolve_local(tz, date.and_time(daily_start));
        let end = resolve_local(tz, date.and_time(daily_end));
        let mut current = start;
        while current <= end && current + slot <= end {
            slots.push(current);
            current += slot;
        }
        date = match date.succ_opt() {
            Some(next) => next,
            None => break,
        };
    }
    Ok(slots)
}

/// Java's `LocalDateTime.atZone(zone).toInstant()` resolution.
fn resolve_local(tz: Tz, naive: NaiveDateTime) -> DateTime<Utc> {
    match tz.from_local_datetime(&naive) {
        LocalResult::Single(dt) => dt.with_timezone(&Utc),
        // Java keeps the earlier offset in an overlap.
        LocalResult::Ambiguous(earlier, _later) => earlier.with_timezone(&Utc),
        // Java shifts a gap time forward by the gap length, which is the same
        // instant you get by applying the offset in effect before the gap.
        LocalResult::None => {
            let mut probe = naive - Duration::hours(48);
            while probe < naive {
                if let Some(offset) = tz.offset_from_local_datetime(&probe).earliest() {
                    return DateTime::from_naive_utc_and_offset(naive - offset.fix(), Utc);
                }
                probe += Duration::minutes(30);
            }
            // Unreachable for real zones; fall back to treating the value as UTC.
            naive.and_utc()
        }
    }
}

pub fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

pub fn time(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).expect("valid time")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(s: &str) -> DateTime<Utc> {
        s.parse().expect("valid instant")
    }

    #[test]
    fn simple_utc_window() {
        let slots = generate_slots_utc(
            date(2026, 1, 5),
            date(2026, 1, 5),
            time(9, 0),
            time(10, 0),
            30,
            "UTC",
        )
        .unwrap();
        assert_eq!(
            slots,
            vec![utc("2026-01-05T09:00:00Z"), utc("2026-01-05T09:30:00Z")]
        );
    }

    #[test]
    fn end_boundary_is_inclusive_when_the_slot_fits_exactly() {
        let slots = generate_slots_utc(
            date(2026, 1, 5),
            date(2026, 1, 5),
            time(9, 0),
            time(10, 0),
            60,
            "UTC",
        )
        .unwrap();
        assert_eq!(slots, vec![utc("2026-01-05T09:00:00Z")]);
    }

    #[test]
    fn multiple_days_in_order() {
        let slots = generate_slots_utc(
            date(2026, 1, 5),
            date(2026, 1, 6),
            time(9, 0),
            time(10, 0),
            30,
            "UTC",
        )
        .unwrap();
        assert_eq!(slots.len(), 4);
        assert_eq!(slots[0], utc("2026-01-05T09:00:00Z"));
        assert_eq!(slots[3], utc("2026-01-06T09:30:00Z"));
    }

    #[test]
    fn spring_forward_steps_in_absolute_time() {
        // 2026-03-08, America/New_York: 02:00 does not exist.
        let slots = generate_slots_utc(
            date(2026, 3, 8),
            date(2026, 3, 8),
            time(1, 0),
            time(4, 0),
            60,
            "America/New_York",
        )
        .unwrap();
        assert_eq!(
            slots,
            vec![utc("2026-03-08T06:00:00Z"), utc("2026-03-08T07:00:00Z")]
        );
    }

    #[test]
    fn gap_time_shifts_forward_like_java() {
        // 02:30 resolves to 03:30 EDT = 07:30Z.
        let slots = generate_slots_utc(
            date(2026, 3, 8),
            date(2026, 3, 8),
            time(2, 30),
            time(4, 0),
            30,
            "America/New_York",
        )
        .unwrap();
        assert_eq!(slots, vec![utc("2026-03-08T07:30:00Z")]);
    }

    #[test]
    fn fall_back_keeps_the_earlier_offset() {
        // 2026-11-01, America/New_York: 01:00 happens twice.
        let slots = generate_slots_utc(
            date(2026, 11, 1),
            date(2026, 11, 1),
            time(0, 0),
            time(3, 0),
            60,
            "America/New_York",
        )
        .unwrap();
        assert_eq!(
            slots,
            vec![
                utc("2026-11-01T04:00:00Z"),
                utc("2026-11-01T05:00:00Z"),
                utc("2026-11-01T06:00:00Z"),
                utc("2026-11-01T07:00:00Z"),
            ]
        );
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(generate_slots_utc(
            date(2026, 1, 5),
            date(2026, 1, 5),
            time(9, 0),
            time(10, 0),
            0,
            "UTC"
        )
        .is_err());
        assert!(generate_slots_utc(
            date(2026, 1, 5),
            date(2026, 1, 5),
            time(9, 0),
            time(10, 0),
            30,
            "Not/AZone"
        )
        .is_err());
    }
}
