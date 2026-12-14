use std::future::Future;
use std::time::Duration;

use sqlx::SqlitePool;

use crate::config::Config;
use crate::service::ai::AiService;
use crate::service::{agent, housekeeping, reminder};

fn spawn_job<F, Fut>(period: Duration, name: &'static str, job: F)
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = anyhow::Result<()>> + Send,
{
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(period);
        tick.tick().await; // the first tick is immediate; jobs run after one period
        loop {
            tick.tick().await;
            if let Err(e) = job().await {
                tracing::warn!("{name} job failed: {e:#}");
            }
        }
    });
}

/// In-process replacement for the five Spring `@Scheduled` jobs.
pub fn spawn(pool: SqlitePool, config: Config) {
    let p = pool.clone();
    let c = config.clone();
    spawn_job(Duration::from_secs(6 * 3600), "reminder", move || {
        let p = p.clone();
        let c = c.clone();
        async move { reminder::remind_non_respondents(&p, &c).await }
    });

    let p = pool.clone();
    spawn_job(Duration::from_secs(3600), "auto-finalize", move || {
        let p = p.clone();
        async move { reminder::auto_finalize_events(&p).await }
    });

    let p = pool.clone();
    let c = config.clone();
    spawn_job(Duration::from_secs(24 * 3600), "housekeeping", move || {
        let p = p.clone();
        let c = c.clone();
        async move {
            housekeeping::hard_delete_expired_events(
                &p,
                c.housekeeping_enabled,
                c.housekeeping_retention_days,
            )
            .await?;
            housekeeping::archive_stale_events(
                &p,
                c.housekeeping_enabled,
                c.housekeeping_stale_days,
            )
            .await?;
            Ok(())
        }
    });

    spawn_job(Duration::from_secs(300), "agent", move || {
        let p = pool.clone();
        let c = config.clone();
        async move {
            let ai = AiService::from_config(&c);
            agent::process_agent_enabled_events(&p, &ai, &c).await
        }
    });
}
