use chrono::Utc;
use lettre::message::header::ContentType;
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use sqlx::SqlitePool;

use crate::config::Config;
use crate::model::event::Event;
use crate::model::participant::Participant;
use crate::repository::event_repo;

async fn send_email(config: &Config, to: &str, subject: &str, html: String) -> anyhow::Result<()> {
    if !config.mail_enabled {
        return Ok(());
    }
    let from: Mailbox = config.mail_from.parse()?;
    let email = Message::builder()
        .from(from)
        .to(to.parse()?)
        .subject(subject)
        .header(ContentType::TEXT_HTML)
        .body(html)?;
    let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.mail_host)
        .port(config.mail_port);
    if !config.mail_username.is_empty() {
        builder = builder.credentials(Credentials::new(
            config.mail_username.clone(),
            config.mail_password.clone(),
        ));
    }
    builder.build().send(email).await?;
    Ok(())
}

fn event_link(config: &Config, event: &Event) -> String {
    format!("{}/e/{}", config.app_url, event.public_id)
}

fn shell(title: &str, body: &str) -> String {
    format!(
        r#"<!doctype html><html><body style="margin:0;padding:24px;background:#0a0a0f;color:#f5f0e1;font-family:Inter,Arial,sans-serif">
<div style="max-width:520px;margin:0 auto;background:#111118;border:1px solid #d4af3722;border-radius:12px;padding:28px">
<div style="font-size:12px;letter-spacing:.18em;text-transform:uppercase;color:#d4af37;margin-bottom:8px">Goblin Scheduler</div>
<h1 style="font-size:22px;margin:0 0 16px">{title}</h1>
{body}
</div></body></html>"#
    )
}

fn button(label: &str, href: &str) -> String {
    format!(
        r#"<a href="{href}" style="display:inline-block;background:#d4af37;color:#0a0a0f;font-weight:600;padding:10px 18px;border-radius:8px;text-decoration:none">{label}</a>"#
    )
}

pub async fn send_participant_welcome(
    pool: &SqlitePool,
    config: &Config,
    participant: &Participant,
) -> anyhow::Result<()> {
    let Some(to) = participant
        .email
        .as_deref()
        .filter(|e| !e.trim().is_empty())
    else {
        return Ok(());
    };
    let event = event_repo::find_by_id(pool, participant.event_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("event not found"))?;
    let link = event_link(config, &event);
    let html = shell(
        &format!("You're invited: {}", event.title),
        &format!(
            "<p>Hi {},</p><p>{}</p><p>Mark your availability here:</p><p>{}</p>",
            participant.display_name,
            event.description.clone().unwrap_or_default(),
            button("Pick your times", &link)
        ),
    );
    send_email(
        config,
        to,
        &format!("You're invited: {}", event.title),
        html,
    )
    .await
}

pub async fn send_event_finalized(
    config: &Config,
    event: &Event,
    participant: &Participant,
) -> anyhow::Result<()> {
    let Some(to) = participant
        .email
        .as_deref()
        .filter(|e| !e.trim().is_empty())
    else {
        return Ok(());
    };
    let Some(slot) = event.final_slot_start else {
        anyhow::bail!("event not finalized");
    };
    let tz: chrono_tz::Tz = event.timezone.parse().unwrap_or(chrono_tz::UTC);
    let local = slot.with_timezone(&tz);
    let final_time = local.format("%A, %B %-d at %-I:%M %p").to_string();
    let ics_link = format!(
        "{}/api/events/{}/final.ics",
        config.app_url, event.public_id
    );
    let html = shell(
        &format!("Finalized: {}", event.title),
        &format!(
            "<p>Hi {},</p><p>The time is locked in.</p><p style=\"font-size:18px;color:#d4af37\">{final_time} ({})</p>{}{}{}",
            participant.display_name,
            event.timezone,
            event.location.as_ref().map(|l| format!("<p>{l}</p>")).unwrap_or_default(),
            event.meeting_url.as_ref().map(|u| format!("<p><a style=\"color:#d4af37\" href=\"{u}\">{u}</a></p>")).unwrap_or_default(),
            button("Add to calendar", &ics_link)
        ),
    );
    send_email(config, to, &format!("Finalized: {}", event.title), html).await
}

pub async fn send_reminder(
    config: &Config,
    event: &Event,
    participant: &Participant,
) -> anyhow::Result<()> {
    let Some(to) = participant
        .email
        .as_deref()
        .filter(|e| !e.trim().is_empty())
    else {
        return Ok(());
    };
    let link = event_link(config, event);
    let deadline = event
        .deadline
        .map(|d| {
            let tz: chrono_tz::Tz = event.timezone.parse().unwrap_or(chrono_tz::UTC);
            format!(
                " before {}",
                d.with_timezone(&tz).format("%A, %B %-d at %-I:%M %p")
            )
        })
        .unwrap_or_default();
    let html = shell(
        &format!("Reminder: {} needs your availability", event.title),
        &format!(
            "<p>Hi {},</p><p>Please mark your availability{deadline}.</p><p>{}</p>",
            participant.display_name,
            button("Mark availability", &link)
        ),
    );
    send_email(
        config,
        to,
        &format!("Reminder: {} needs your availability", event.title),
        html,
    )
    .await
}

/// Java-parity helper used by tests and the ICS route.
pub fn friendly_time(slot: chrono::DateTime<Utc>, timezone: &str) -> String {
    let tz: chrono_tz::Tz = timezone.parse().unwrap_or(chrono_tz::UTC);
    slot.with_timezone(&tz)
        .format("%A, %B %-d at %-I:%M %p")
        .to_string()
}
