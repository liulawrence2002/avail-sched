use chrono::{DateTime, Utc};
use sqlx::{Row, SqlitePool};

use super::{opt_ts, ts};
use crate::model::participant::{AvailabilityItem, Participant, ParticipantAvailabilityView};
use crate::util::timefmt;

fn map_participant(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<Participant> {
    Ok(Participant {
        id: row.try_get("id")?,
        event_id: row.try_get("event_id")?,
        token: row.try_get("token")?,
        display_name: row.try_get("display_name")?,
        email: row.try_get("email")?,
        created_at: opt_ts(row, "created_at")?,
    })
}

fn map_item(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<AvailabilityItem> {
    Ok(AvailabilityItem {
        id: row.try_get("id")?,
        participant_id: row.try_get("participant_id")?,
        slot_start: ts(row, "slot_start")?,
        weight_hundredths: row.try_get("weight_hundredths")?,
    })
}

pub async fn insert(pool: &SqlitePool, participant: &mut Participant) -> anyhow::Result<()> {
    let created_at = participant.created_at.unwrap_or_else(Utc::now);
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO participants (event_id, token, display_name, email, created_at) VALUES (?,?,?,?,?) RETURNING id",
    )
    .bind(participant.event_id)
    .bind(&participant.token)
    .bind(&participant.display_name)
    .bind(&participant.email)
    .bind(timefmt::to_db_ts(created_at))
    .fetch_one(pool)
    .await?;
    participant.id = id;
    participant.created_at = Some(created_at);
    Ok(())
}

pub async fn find_by_token(pool: &SqlitePool, token: &str) -> anyhow::Result<Option<Participant>> {
    let row = sqlx::query("SELECT * FROM participants WHERE token = ?")
        .bind(token)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_participant).transpose()
}

pub async fn find_by_event_id_and_email(
    pool: &SqlitePool,
    event_id: i64,
    email: &str,
) -> anyhow::Result<Option<Participant>> {
    let row = sqlx::query("SELECT * FROM participants WHERE event_id = ? AND email = ?")
        .bind(event_id)
        .bind(email)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_participant).transpose()
}

pub async fn find_by_event_id(
    pool: &SqlitePool,
    event_id: i64,
) -> anyhow::Result<Vec<Participant>> {
    let rows = sqlx::query("SELECT * FROM participants WHERE event_id = ?")
        .bind(event_id)
        .fetch_all(pool)
        .await?;
    rows.iter().map(map_participant).collect()
}

pub async fn find_items_by_participant_id(
    pool: &SqlitePool,
    participant_id: i64,
) -> anyhow::Result<Vec<AvailabilityItem>> {
    let rows = sqlx::query("SELECT * FROM availability_items WHERE participant_id = ?")
        .bind(participant_id)
        .fetch_all(pool)
        .await?;
    rows.iter().map(map_item).collect()
}

pub async fn delete_items_by_participant_id(
    pool: &SqlitePool,
    participant_id: i64,
) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM availability_items WHERE participant_id = ?")
        .bind(participant_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// One upsert per item, like the Java `saveItems`. Callers pass already
/// validated, de-duplicated items.
pub async fn upsert_items(
    pool: &SqlitePool,
    participant_id: i64,
    items: &[(DateTime<Utc>, i64)],
) -> anyhow::Result<()> {
    for (slot_start, weight_hundredths) in items {
        sqlx::query(
            "INSERT INTO availability_items (participant_id, slot_start, weight_hundredths) VALUES (?,?,?)
             ON CONFLICT (participant_id, slot_start) DO UPDATE SET weight_hundredths = excluded.weight_hundredths",
        )
        .bind(participant_id)
        .bind(timefmt::to_db_ts(*slot_start))
        .bind(weight_hundredths)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn find_all_availability_by_event_id(
    pool: &SqlitePool,
    event_id: i64,
) -> anyhow::Result<Vec<ParticipantAvailabilityView>> {
    let rows = sqlx::query(
        r#"
        SELECT p.id AS participant_id, p.display_name, p.email, a.slot_start, a.weight_hundredths
        FROM participants p
        LEFT JOIN availability_items a ON p.id = a.participant_id
        WHERE p.event_id = ?
        "#,
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|row| {
            let slot_start: Option<String> = row.try_get("slot_start")?;
            Ok(ParticipantAvailabilityView {
                participant_id: row.try_get("participant_id")?,
                display_name: row.try_get("display_name")?,
                email: row.try_get("email")?,
                slot_start: match slot_start {
                    Some(s) => Some(timefmt::parse_instant(&s)?),
                    None => None,
                },
                weight_hundredths: row.try_get("weight_hundredths")?,
            })
        })
        .collect()
}
