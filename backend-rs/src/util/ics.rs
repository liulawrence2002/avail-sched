use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::model::event::Event;

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn ics_time(dt: DateTime<Utc>) -> String {
    dt.format("%Y%m%dT%H%M%SZ").to_string()
}

/// Port of `ICSGenerator.generate`. Callers must check the event is finalized.
pub fn generate(event: &Event) -> anyhow::Result<String> {
    let start = event
        .final_slot_start
        .ok_or_else(|| anyhow::anyhow!("Event not finalized"))?;
    let end = start + chrono::Duration::minutes(event.duration_minutes as i64);
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//Goblin Scheduler//EN".to_string(),
        "BEGIN:VEVENT".to_string(),
        format!("UID:{}@goblin-scheduler", Uuid::new_v4()),
        format!("DTSTAMP:{}", ics_time(Utc::now())),
        format!("DTSTART:{}", ics_time(start)),
        format!("DTEND:{}", ics_time(end)),
        format!("SUMMARY:{}", escape(&event.title)),
    ];
    if let Some(description) = &event.description {
        if !description.trim().is_empty() {
            lines.push(format!("DESCRIPTION:{}", escape(description)));
        }
    }
    if let Some(location) = &event.location {
        lines.push(format!("LOCATION:{}", escape(location)));
    }
    if let Some(url) = &event.meeting_url {
        lines.push(format!("URL:{}", escape(url)));
    }
    lines.push("END:VEVENT".to_string());
    lines.push("END:VCALENDAR".to_string());
    Ok(lines.join("\r\n") + "\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::timefmt;

    #[test]
    fn escapes_in_the_java_order() {
        assert_eq!(escape("a\\b;c,d\ne\rf"), "a\\\\b\\;c\\,d\\nef");
        assert_eq!(escape("plain"), "plain");
    }

    #[test]
    fn emits_the_expected_shape() {
        let event = Event {
            title: "Dinner, with goblins".into(),
            description: Some("Bring snacks".into()),
            duration_minutes: 60,
            final_slot_start: Some(timefmt::parse_instant("2026-01-05T18:00:00Z").unwrap()),
            ..Default::default()
        };
        let ics = generate(&event).unwrap();
        assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(ics.contains("DTSTART:20260105T180000Z\r\n"));
        assert!(ics.contains("DTEND:20260105T190000Z\r\n"));
        assert!(ics.contains("SUMMARY:Dinner\\, with goblins\r\n"));
        assert!(ics.contains("DESCRIPTION:Bring snacks\r\n"));
        assert!(ics.ends_with("END:VCALENDAR\r\n"));
    }

    #[test]
    fn rejects_unfinalized_events() {
        assert!(generate(&Event::default()).is_err());
    }
}
