use chrono::{DateTime, NaiveDate, NaiveTime, SecondsFormat, Timelike, Utc};

/// Formats an instant exactly like Java's `Instant.toString()`: RFC 3339 in UTC,
/// with fractional seconds only when non-zero, in groups of 3 digits.
pub fn format_instant(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

pub fn parse_instant(s: &str) -> anyhow::Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(s)?.with_timezone(&Utc))
}

/// Fixed-width UTC timestamp for database storage. Fixed millisecond precision
/// keeps lexicographic ordering identical to chronological ordering.
pub fn to_db_ts(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn parse_instant_opt(s: Option<&str>) -> anyhow::Result<Option<DateTime<Utc>>> {
    match s {
        Some(raw) if !raw.is_empty() => Ok(Some(parse_instant(raw)?)),
        _ => Ok(None),
    }
}

pub fn format_date(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

pub fn parse_date(s: &str) -> anyhow::Result<NaiveDate> {
    Ok(NaiveDate::parse_from_str(s, "%Y-%m-%d")?)
}

/// Java `LocalTime.toString()`: seconds are omitted when zero.
pub fn format_time(t: NaiveTime) -> String {
    if t.second() == 0 && t.nanosecond() == 0 {
        t.format("%H:%M").to_string()
    } else {
        t.format("%H:%M:%S%.f").to_string()
    }
}

pub fn parse_time(s: &str) -> anyhow::Result<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(s, "%H:%M:%S"))
        .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instants_round_trip_like_java() {
        let dt = parse_instant("2026-01-05T09:00:00Z").unwrap();
        assert_eq!(format_instant(dt), "2026-01-05T09:00:00Z");
        let dt = parse_instant("2026-01-05T09:00:00.123456Z").unwrap();
        assert_eq!(format_instant(dt), "2026-01-05T09:00:00.123456Z");
        let dt = parse_instant("2026-01-05T10:00:00+01:00").unwrap();
        assert_eq!(format_instant(dt), "2026-01-05T09:00:00Z");
    }

    #[test]
    fn times_match_java_to_string() {
        assert_eq!(format_time(parse_time("09:00").unwrap()), "09:00");
        assert_eq!(format_time(parse_time("09:00:30").unwrap()), "09:00:30");
    }
}
