use sqlx::SqlitePool;

use crate::repository::event_repo;

pub async fn hard_delete_expired_events(
    pool: &SqlitePool,
    enabled: bool,
    retention_days: i64,
) -> anyhow::Result<u64> {
    if !enabled {
        return Ok(0);
    }
    let deleted = event_repo::hard_delete_expired(pool, retention_days).await?;
    if deleted > 0 {
        tracing::info!("hard-deleted {deleted} expired events");
    }
    Ok(deleted)
}

pub async fn archive_stale_events(
    pool: &SqlitePool,
    enabled: bool,
    stale_days: i64,
) -> anyhow::Result<u64> {
    if !enabled {
        return Ok(0);
    }
    let archived = event_repo::archive_stale(pool, stale_days).await?;
    if archived > 0 {
        tracing::info!("archived {archived} stale events");
    }
    Ok(archived)
}
