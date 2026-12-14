use sqlx::{Row, SqlitePool};

use super::opt_ts;
use crate::model::misc::User;
use crate::util::timefmt;

fn map_user(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<User> {
    Ok(User {
        id: row.try_get("id")?,
        email: row.try_get("email")?,
        password_hash: row.try_get("password_hash")?,
        display_name: row.try_get("display_name")?,
        created_at: opt_ts(row, "created_at")?,
        updated_at: opt_ts(row, "updated_at")?,
    })
}

pub async fn find_by_email(pool: &SqlitePool, email: &str) -> anyhow::Result<Option<User>> {
    let row = sqlx::query("SELECT * FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_user).transpose()
}

pub async fn exists_by_email(pool: &SqlitePool, email: &str) -> anyhow::Result<bool> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE email = ?")
        .bind(email)
        .fetch_one(pool)
        .await?;
    Ok(count > 0)
}

pub async fn insert(pool: &SqlitePool, user: &mut User) -> anyhow::Result<()> {
    let now = chrono::Utc::now();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO users (email, password_hash, display_name, created_at, updated_at) VALUES (?,?,?,?,?) RETURNING id",
    )
    .bind(&user.email)
    .bind(&user.password_hash)
    .bind(&user.display_name)
    .bind(timefmt::to_db_ts(now))
    .bind(timefmt::to_db_ts(now))
    .fetch_one(pool)
    .await?;
    user.id = id;
    user.created_at = Some(now);
    user.updated_at = Some(now);
    Ok(())
}
