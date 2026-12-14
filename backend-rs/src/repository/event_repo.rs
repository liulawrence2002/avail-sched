use chrono::{DateTime, Duration, Utc};
use sqlx::{Row, SqlitePool};

use super::{boolean, date, opt_ts, time};
use crate::model::event::{Event, ResultsVisibility};
use crate::util::timefmt;

fn map_event(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<Event> {
    Ok(Event {
        id: row.try_get("id")?,
        public_id: row.try_get("public_id")?,
        host_token: row.try_get("host_token")?,
        title: row.try_get("title")?,
        description: row.try_get("description")?,
        timezone: row.try_get("timezone")?,
        slot_minutes: row.try_get("slot_minutes")?,
        duration_minutes: row.try_get("duration_minutes")?,
        start_date: date(row, "start_date")?,
        end_date: date(row, "end_date")?,
        daily_start_time: time(row, "daily_start_time")?,
        daily_end_time: time(row, "daily_end_time")?,
        results_visibility: ResultsVisibility::parse(
            &row.try_get::<String, _>("results_visibility")?,
        )
        .unwrap_or(ResultsVisibility::AggregatePublic),
        view_count: row.try_get("view_count")?,
        respondent_count: row.try_get("respondent_count")?,
        final_slot_start: opt_ts(row, "final_slot_start")?,
        finalized_at: opt_ts(row, "finalized_at")?,
        created_at: opt_ts(row, "created_at")?,
        location: row.try_get("location")?,
        meeting_url: row.try_get("meeting_url")?,
        deleted_at: opt_ts(row, "deleted_at")?,
        user_id: row.try_get("user_id")?,
        deadline: opt_ts(row, "deadline")?,
        auto_finalize: boolean(row, "auto_finalize")?,
        reminder_sent_at: opt_ts(row, "reminder_sent_at")?,
        agent_enabled: boolean(row, "agent_enabled")?,
        series_id: row.try_get("series_id")?,
        series_index: row.try_get("series_index")?,
    })
}

pub async fn insert(pool: &SqlitePool, event: &mut Event) -> anyhow::Result<()> {
    let created_at = event.created_at.unwrap_or_else(Utc::now);
    let id: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO events (
            public_id, host_token, title, description, timezone, slot_minutes, duration_minutes,
            start_date, end_date, daily_start_time, daily_end_time, location, meeting_url,
            results_visibility, view_count, respondent_count, final_slot_start, finalized_at,
            created_at, deadline, auto_finalize, reminder_sent_at, agent_enabled, series_id,
            series_index, user_id
        ) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
        RETURNING id
        "#,
    )
    .bind(&event.public_id)
    .bind(&event.host_token)
    .bind(&event.title)
    .bind(&event.description)
    .bind(&event.timezone)
    .bind(event.slot_minutes)
    .bind(event.duration_minutes)
    .bind(timefmt::format_date(event.start_date))
    .bind(timefmt::format_date(event.end_date))
    .bind(timefmt::format_time(event.daily_start_time))
    .bind(timefmt::format_time(event.daily_end_time))
    .bind(&event.location)
    .bind(&event.meeting_url)
    .bind(event.results_visibility.as_str())
    .bind(event.view_count)
    .bind(event.respondent_count)
    .bind(event.final_slot_start.map(timefmt::format_instant))
    .bind(event.finalized_at.map(timefmt::format_instant))
    .bind(timefmt::to_db_ts(created_at))
    .bind(event.deadline.map(timefmt::format_instant))
    .bind(event.auto_finalize as i64)
    .bind(event.reminder_sent_at.map(timefmt::format_instant))
    .bind(event.agent_enabled as i64)
    .bind(&event.series_id)
    .bind(event.series_index)
    .bind(event.user_id)
    .fetch_one(pool)
    .await?;
    event.id = id;
    event.created_at = Some(created_at);
    Ok(())
}

pub async fn find_by_public_id(
    pool: &SqlitePool,
    public_id: &str,
) -> anyhow::Result<Option<Event>> {
    let row = sqlx::query("SELECT * FROM events WHERE public_id = ? AND deleted_at IS NULL")
        .bind(public_id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_event).transpose()
}

pub async fn find_by_id(pool: &SqlitePool, id: i64) -> anyhow::Result<Option<Event>> {
    let row = sqlx::query("SELECT * FROM events WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_event).transpose()
}

pub async fn find_by_host_token(
    pool: &SqlitePool,
    host_token: &str,
) -> anyhow::Result<Option<Event>> {
    let row = sqlx::query("SELECT * FROM events WHERE host_token = ? AND deleted_at IS NULL")
        .bind(host_token)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_event).transpose()
}

pub async fn find_by_host_tokens(
    pool: &SqlitePool,
    host_tokens: &[String],
) -> anyhow::Result<Vec<Event>> {
    if host_tokens.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = vec!["?"; host_tokens.len()].join(",");
    let sql = format!(
        "SELECT * FROM events WHERE host_token IN ({placeholders}) AND deleted_at IS NULL ORDER BY created_at DESC"
    );
    let mut query = sqlx::query(&sql);
    for token in host_tokens {
        query = query.bind(token);
    }
    let rows = query.fetch_all(pool).await?;
    rows.iter().map(map_event).collect()
}

pub async fn find_by_user_id(pool: &SqlitePool, user_id: i64) -> anyhow::Result<Vec<Event>> {
    let rows = sqlx::query(
        "SELECT * FROM events WHERE user_id = ? AND deleted_at IS NULL ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_event).collect()
}

pub async fn increment_view_count(pool: &SqlitePool, public_id: &str) -> anyhow::Result<()> {
    sqlx::query("UPDATE events SET view_count = view_count + 1 WHERE public_id = ?")
        .bind(public_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn increment_respondent_count(pool: &SqlitePool, event_id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE events SET respondent_count = respondent_count + 1 WHERE id = ?")
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn finalize(
    pool: &SqlitePool,
    event_id: i64,
    slot_start: DateTime<Utc>,
    finalized_at: DateTime<Utc>,
) -> anyhow::Result<()> {
    sqlx::query("UPDATE events SET final_slot_start = ?, finalized_at = ? WHERE id = ?")
        .bind(timefmt::to_db_ts(slot_start))
        .bind(timefmt::to_db_ts(finalized_at))
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update(pool: &SqlitePool, event: &Event) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        UPDATE events SET
            title = ?, description = ?, timezone = ?, slot_minutes = ?, duration_minutes = ?,
            start_date = ?, end_date = ?, daily_start_time = ?, daily_end_time = ?, location = ?,
            meeting_url = ?, results_visibility = ?, deadline = ?, auto_finalize = ?,
            agent_enabled = ?, series_id = ?, series_index = ?
        WHERE id = ? AND deleted_at IS NULL
        "#,
    )
    .bind(&event.title)
    .bind(&event.description)
    .bind(&event.timezone)
    .bind(event.slot_minutes)
    .bind(event.duration_minutes)
    .bind(timefmt::format_date(event.start_date))
    .bind(timefmt::format_date(event.end_date))
    .bind(timefmt::format_time(event.daily_start_time))
    .bind(timefmt::format_time(event.daily_end_time))
    .bind(&event.location)
    .bind(&event.meeting_url)
    .bind(event.results_visibility.as_str())
    .bind(event.deadline.map(timefmt::format_instant))
    .bind(event.auto_finalize as i64)
    .bind(event.agent_enabled as i64)
    .bind(&event.series_id)
    .bind(event.series_index)
    .bind(event.id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn soft_delete(pool: &SqlitePool, event_id: i64) -> anyhow::Result<()> {
    let now = timefmt::to_db_ts(Utc::now());
    sqlx::query("UPDATE events SET deleted_at = ? WHERE id = ? AND deleted_at IS NULL")
        .bind(now)
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn hard_delete_expired(pool: &SqlitePool, retention_days: i64) -> anyhow::Result<u64> {
    let cutoff = timefmt::to_db_ts(Utc::now() - Duration::days(retention_days));
    let result = sqlx::query("DELETE FROM events WHERE deleted_at < ?")
        .bind(cutoff)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

pub async fn archive_stale(pool: &SqlitePool, stale_days: i64) -> anyhow::Result<u64> {
    let now = Utc::now();
    let cutoff = timefmt::to_db_ts(now - Duration::days(stale_days));
    let result = sqlx::query(
        r#"
        UPDATE events SET deleted_at = ?
        WHERE created_at < ? AND respondent_count = 0 AND deleted_at IS NULL AND finalized_at IS NULL
        "#,
    )
    .bind(timefmt::to_db_ts(now))
    .bind(cutoff)
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

pub async fn find_events_with_upcoming_deadlines(
    pool: &SqlitePool,
    hours_ahead: i64,
) -> anyhow::Result<Vec<Event>> {
    let now = Utc::now();
    let limit = timefmt::to_db_ts(now + Duration::hours(hours_ahead));
    let now_s = timefmt::to_db_ts(now);
    let rows = sqlx::query(
        r#"
        SELECT * FROM events
        WHERE deadline IS NOT NULL AND deadline <= ? AND deadline > ?
          AND finalized_at IS NULL AND deleted_at IS NULL
          AND (reminder_sent_at IS NULL OR julianday(reminder_sent_at) < julianday(deadline) - 0.5)
        "#,
    )
    .bind(limit)
    .bind(now_s)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_event).collect()
}

pub async fn find_events_past_deadline(pool: &SqlitePool) -> anyhow::Result<Vec<Event>> {
    let now = timefmt::to_db_ts(Utc::now());
    let rows = sqlx::query(
        r#"
        SELECT * FROM events
        WHERE deadline IS NOT NULL AND deadline <= ? AND finalized_at IS NULL AND deleted_at IS NULL
          AND auto_finalize = 1 AND respondent_count > 0
        "#,
    )
    .bind(now)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_event).collect()
}

pub async fn mark_reminder_sent(pool: &SqlitePool, event_id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE events SET reminder_sent_at = ? WHERE id = ?")
        .bind(timefmt::to_db_ts(Utc::now()))
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn find_agent_enabled(pool: &SqlitePool) -> anyhow::Result<Vec<Event>> {
    let rows = sqlx::query(
        "SELECT * FROM events WHERE agent_enabled = 1 AND finalized_at IS NULL AND deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_event).collect()
}

pub async fn update_agent_enabled(
    pool: &SqlitePool,
    event_id: i64,
    enabled: bool,
) -> anyhow::Result<()> {
    sqlx::query("UPDATE events SET agent_enabled = ? WHERE id = ?")
        .bind(enabled as i64)
        .bind(event_id)
        .execute(pool)
        .await?;
    Ok(())
}
