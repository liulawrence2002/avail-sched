use chrono::Duration;
use serde_json::json;

use crate::model::event::Event;
use crate::model::misc::UserToken;
use crate::util::timefmt;

pub async fn create_calendar_event(token: &UserToken, event: &Event) -> anyhow::Result<String> {
    let start = event
        .final_slot_start
        .ok_or_else(|| anyhow::anyhow!("Event not finalized"))?;
    let end = start + Duration::minutes(event.duration_minutes as i64);
    let body = json!({
        "summary": event.title,
        "description": event.description.clone().unwrap_or_else(|| "Scheduled via Goblin Scheduler".into()),
        "location": event.location.clone().unwrap_or_default(),
        "start": { "dateTime": timefmt::format_instant(start), "timeZone": event.timezone },
        "end": { "dateTime": timefmt::format_instant(end), "timeZone": event.timezone },
    });
    let response = reqwest::Client::new()
        .post("https://www.googleapis.com/calendar/v3/calendars/primary/events")
        .bearer_auth(&token.access_token)
        .json(&body)
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("Failed to create calendar event: {status}");
    }
    let data: serde_json::Value = response.json().await?;
    Ok(data
        .get("htmlLink")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string())
}

pub fn oauth_redirect_uri(app_url: &str) -> String {
    format!(
        "{}/api/oauth/google/callback",
        app_url.trim_end_matches('/')
    )
}

pub fn authorize_url(client_id: &str, redirect_uri: &str) -> anyhow::Result<String> {
    let mut url = reqwest::Url::parse("https://accounts.google.com/o/oauth2/v2/auth")?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", "https://www.googleapis.com/auth/calendar.events")
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent");
    Ok(url.to_string())
}
