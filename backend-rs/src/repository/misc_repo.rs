use chrono::{DateTime, Utc};
use sqlx::{Row, SqlitePool};

use super::{opt_ts, ts};
use crate::model::misc::{AgentAction, EventComment, EventNote, EventTemplate, UserToken};
use crate::util::timefmt;

// ---------------------------------------------------------------- notes

fn map_note(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<EventNote> {
    Ok(EventNote {
        id: row.try_get("id")?,
        event_id: row.try_get("event_id")?,
        content: row.try_get("content")?,
        created_at: ts(row, "created_at")?,
        updated_at: ts(row, "updated_at")?,
    })
}

pub async fn insert_note(
    pool: &SqlitePool,
    event_id: i64,
    content: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<EventNote> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO event_notes (event_id, content, created_at, updated_at) VALUES (?,?,?,?) RETURNING id",
    )
    .bind(event_id)
    .bind(content)
    .bind(timefmt::to_db_ts(now))
    .bind(timefmt::to_db_ts(now))
    .fetch_one(pool)
    .await?;
    Ok(EventNote {
        id,
        event_id,
        content: content.to_string(),
        created_at: now,
        updated_at: now,
    })
}

pub async fn update_note(
    pool: &SqlitePool,
    note_id: i64,
    event_id: i64,
    content: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    sqlx::query("UPDATE event_notes SET content = ?, updated_at = ? WHERE id = ? AND event_id = ?")
        .bind(content)
        .bind(timefmt::to_db_ts(now))
        .bind(note_id)
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn find_note_by_event_id(
    pool: &SqlitePool,
    event_id: i64,
) -> anyhow::Result<Option<EventNote>> {
    let row = sqlx::query(
        "SELECT * FROM event_notes WHERE event_id = ? ORDER BY updated_at DESC LIMIT 1",
    )
    .bind(event_id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(map_note).transpose()
}

// ---------------------------------------------------------------- comments

fn map_comment(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<EventComment> {
    Ok(EventComment {
        id: row.try_get("id")?,
        event_id: row.try_get("event_id")?,
        participant_id: row.try_get("participant_id")?,
        author_name: row.try_get("author_name")?,
        content: row.try_get("content")?,
        created_at: ts(row, "created_at")?,
    })
}

pub async fn find_comments_by_event_id(
    pool: &SqlitePool,
    event_id: i64,
) -> anyhow::Result<Vec<EventComment>> {
    let rows =
        sqlx::query("SELECT * FROM event_comments WHERE event_id = ? ORDER BY created_at ASC")
            .bind(event_id)
            .fetch_all(pool)
            .await?;
    rows.iter().map(map_comment).collect()
}

pub async fn insert_comment(
    pool: &SqlitePool,
    event_id: i64,
    participant_id: Option<i64>,
    author_name: &str,
    content: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<EventComment> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO event_comments (event_id, participant_id, author_name, content, created_at)
         VALUES (?,?,?,?,?) RETURNING id",
    )
    .bind(event_id)
    .bind(participant_id)
    .bind(author_name)
    .bind(content)
    .bind(timefmt::to_db_ts(now))
    .fetch_one(pool)
    .await?;
    Ok(EventComment {
        id,
        event_id,
        participant_id,
        author_name: author_name.to_string(),
        content: content.to_string(),
        created_at: now,
    })
}

// ---------------------------------------------------------------- templates

fn map_template(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<EventTemplate> {
    Ok(EventTemplate {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
        timezone: row.try_get("timezone")?,
        slot_minutes: row.try_get("slot_minutes")?,
        duration_minutes: row.try_get("duration_minutes")?,
        daily_start_time: row.try_get("daily_start_time")?,
        daily_end_time: row.try_get("daily_end_time")?,
        results_visibility: row.try_get("results_visibility")?,
        location: row.try_get("location")?,
        meeting_url: row.try_get("meeting_url")?,
        created_at: opt_ts(row, "created_at")?,
    })
}

pub async fn find_all_templates(pool: &SqlitePool) -> anyhow::Result<Vec<EventTemplate>> {
    let rows = sqlx::query("SELECT * FROM event_templates ORDER BY created_at DESC")
        .fetch_all(pool)
        .await?;
    rows.iter().map(map_template).collect()
}

pub async fn find_template_by_id(
    pool: &SqlitePool,
    id: i64,
) -> anyhow::Result<Option<EventTemplate>> {
    let row = sqlx::query("SELECT * FROM event_templates WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_template).transpose()
}

pub async fn insert_template(
    pool: &SqlitePool,
    template: &EventTemplate,
) -> anyhow::Result<EventTemplate> {
    let now = Utc::now();
    let id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO event_templates (
            name, description, timezone, slot_minutes, duration_minutes, daily_start_time,
            daily_end_time, results_visibility, location, meeting_url, created_at
        ) VALUES (?,?,?,?,?,?,?,?,?,?,?) RETURNING id
        "#,
    )
    .bind(&template.name)
    .bind(&template.description)
    .bind(&template.timezone)
    .bind(template.slot_minutes)
    .bind(template.duration_minutes)
    .bind(&template.daily_start_time)
    .bind(&template.daily_end_time)
    .bind(&template.results_visibility)
    .bind(&template.location)
    .bind(&template.meeting_url)
    .bind(timefmt::to_db_ts(now))
    .fetch_one(pool)
    .await?;
    let mut saved = template.clone();
    saved.id = id;
    saved.created_at = Some(now);
    Ok(saved)
}

pub async fn delete_template(pool: &SqlitePool, id: i64) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM event_templates WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------- user tokens

fn map_user_token(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<UserToken> {
    Ok(UserToken {
        id: row.try_get("id")?,
        provider: row.try_get("provider")?,
        provider_user_id: row.try_get("provider_user_id")?,
        access_token: row.try_get("access_token")?,
        refresh_token: row.try_get("refresh_token")?,
        expires_at: opt_ts(row, "expires_at")?,
    })
}

pub async fn find_user_token(
    pool: &SqlitePool,
    provider: &str,
    provider_user_id: &str,
) -> anyhow::Result<Option<UserToken>> {
    let row = sqlx::query("SELECT * FROM user_tokens WHERE provider = ? AND provider_user_id = ?")
        .bind(provider)
        .bind(provider_user_id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_user_token).transpose()
}

pub async fn upsert_user_token(
    pool: &SqlitePool,
    provider: &str,
    provider_user_id: &str,
    access_token: &str,
    refresh_token: Option<&str>,
    expires_at: Option<DateTime<Utc>>,
) -> anyhow::Result<()> {
    let now = timefmt::to_db_ts(Utc::now());
    sqlx::query(
        r#"
        INSERT INTO user_tokens (provider, provider_user_id, access_token, refresh_token, expires_at, created_at, updated_at)
        VALUES (?,?,?,?,?,?,?)
        ON CONFLICT (provider, provider_user_id) DO UPDATE SET
            access_token = excluded.access_token,
            refresh_token = COALESCE(excluded.refresh_token, user_tokens.refresh_token),
            expires_at = excluded.expires_at,
            updated_at = excluded.updated_at
        "#,
    )
    .bind(provider)
    .bind(provider_user_id)
    .bind(access_token)
    .bind(refresh_token)
    .bind(expires_at.map(timefmt::to_db_ts))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------- AI chat

pub async fn save_chat_message(
    pool: &SqlitePool,
    event_id: i64,
    role: &str,
    content: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO ai_chat_messages (event_id, role, content, created_at) VALUES (?,?,?,?)",
    )
    .bind(event_id)
    .bind(role)
    .bind(content)
    .bind(timefmt::to_db_ts(now))
    .execute(pool)
    .await?;
    Ok(())
}

/// Last `limit` messages in chronological order. The Java version selected the
/// oldest 20, which dropped recent turns; this selects the newest window.
pub async fn get_chat_history(
    pool: &SqlitePool,
    event_id: i64,
    limit: i64,
) -> anyhow::Result<Vec<(String, String)>> {
    let rows = sqlx::query(
        r#"
        SELECT role, content FROM (
            SELECT id, role, content, created_at FROM ai_chat_messages
            WHERE event_id = ? ORDER BY created_at DESC, id DESC LIMIT ?
        ) ORDER BY created_at ASC, id ASC
        "#,
    )
    .bind(event_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|row| Ok((row.try_get("role")?, row.try_get("content")?)))
        .collect()
}

pub async fn delete_chat_by_event_id(pool: &SqlitePool, event_id: i64) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM ai_chat_messages WHERE event_id = ?")
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------- agent actions

fn map_agent_action(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<AgentAction> {
    Ok(AgentAction {
        id: row.try_get("id")?,
        action_type: row.try_get("action_type")?,
        status: row.try_get("status")?,
        payload: row.try_get("payload")?,
        result: row.try_get("result")?,
        created_at: ts(row, "created_at")?,
        executed_at: opt_ts(row, "executed_at")?,
    })
}

pub async fn insert_agent_action(
    pool: &SqlitePool,
    event_id: i64,
    action_type: &str,
    status: &str,
    payload: &str,
    result: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    let executed_at = if status == "completed" {
        Some(timefmt::to_db_ts(now))
    } else {
        None
    };
    sqlx::query(
        "INSERT INTO agent_actions (event_id, action_type, status, payload, result, created_at, executed_at)
         VALUES (?,?,?,?,?,?,?)",
    )
    .bind(event_id)
    .bind(action_type)
    .bind(status)
    .bind(payload)
    .bind(result)
    .bind(timefmt::to_db_ts(now))
    .bind(executed_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_agent_actions(
    pool: &SqlitePool,
    event_id: i64,
    limit: i64,
) -> anyhow::Result<Vec<AgentAction>> {
    let rows = sqlx::query(
        "SELECT * FROM agent_actions WHERE event_id = ? ORDER BY created_at DESC, id DESC LIMIT ?",
    )
    .bind(event_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_agent_action).collect()
}

pub async fn last_agent_action_time(
    pool: &SqlitePool,
    event_id: i64,
) -> anyhow::Result<Option<DateTime<Utc>>> {
    let raw: Option<String> =
        sqlx::query_scalar("SELECT MAX(created_at) FROM agent_actions WHERE event_id = ?")
            .bind(event_id)
            .fetch_one(pool)
            .await?;
    match raw {
        Some(s) => Ok(Some(timefmt::parse_instant(&s)?)),
        None => Ok(None),
    }
}
