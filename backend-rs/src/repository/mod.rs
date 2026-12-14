pub mod event_repo;
pub mod misc_repo;
pub mod participant_repo;
pub mod user_repo;

use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use sqlx::sqlite::SqliteRow;
use sqlx::Row;

use crate::util::timefmt;

pub fn ts(row: &SqliteRow, col: &str) -> anyhow::Result<DateTime<Utc>> {
    let raw: String = row.try_get(col)?;
    timefmt::parse_instant(&raw)
}

pub fn opt_ts(row: &SqliteRow, col: &str) -> anyhow::Result<Option<DateTime<Utc>>> {
    let raw: Option<String> = row.try_get(col)?;
    match raw {
        Some(s) => Ok(Some(timefmt::parse_instant(&s)?)),
        None => Ok(None),
    }
}

pub fn date(row: &SqliteRow, col: &str) -> anyhow::Result<NaiveDate> {
    let raw: String = row.try_get(col)?;
    timefmt::parse_date(&raw)
}

pub fn time(row: &SqliteRow, col: &str) -> anyhow::Result<NaiveTime> {
    let raw: String = row.try_get(col)?;
    timefmt::parse_time(&raw)
}

pub fn boolean(row: &SqliteRow, col: &str) -> anyhow::Result<bool> {
    Ok(row.try_get::<i64, _>(col)? != 0)
}
