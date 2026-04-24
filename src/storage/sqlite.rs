use async_trait::async_trait;
use color_eyre::Result;
use sqlx::SqlitePool;

use super::Storage;
use crate::models::CronJob;

pub struct SqliteStorage {
    pool: SqlitePool,
}

impl SqliteStorage {
    pub async fn new(path: &str) -> Result<Self> {
        let url = format!("sqlite://{}?mode=rwc", path);
        let pool = SqlitePool::connect(&url).await?;

        // Run migration inline — no migrations directory needed
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS cron_jobs (
                id      INTEGER PRIMARY KEY,
                name    TEXT NOT NULL,
                command TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                min     TEXT NOT NULL DEFAULT '*',
                hour    TEXT NOT NULL DEFAULT '*',
                dom     TEXT NOT NULL DEFAULT '*',
                mon     TEXT NOT NULL DEFAULT '*',
                dow     TEXT NOT NULL DEFAULT '*',
                mailto  TEXT
            )",
        )
        .execute(&pool)
        .await?;

        Ok(Self { pool })
    }
}

#[async_trait]
impl Storage for SqliteStorage {
    async fn list_cron_jobs(&mut self) -> Result<Vec<CronJob>> {
        let jobs = sqlx::query_as::<_, CronJob>(
            "SELECT id, name, command, enabled, min, hour, dom, mon, dow, mailto
             FROM cron_jobs ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(jobs)
    }

    async fn get_cron_job(&mut self, id: i64) -> Result<Option<CronJob>> {
        let job = sqlx::query_as::<_, CronJob>(
            "SELECT id, name, command, enabled, min, hour, dom, mon, dow, mailto
             FROM cron_jobs WHERE id = ?",
        )
        .bind(id as i64)
        .fetch_optional(&self.pool)
        .await?;
        Ok(job)
    }

    async fn save_cron_job(&mut self, job: &CronJob) -> Result<()> {
        sqlx::query(
            "INSERT OR REPLACE INTO cron_jobs
             (id, name, command, enabled, min, hour, dom, mon, dow, mailto)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(job.id as i64)
        .bind(&job.name)
        .bind(&job.command)
        .bind(job.enabled)
        .bind(&job.min)
        .bind(&job.hour)
        .bind(&job.dom)
        .bind(&job.mon)
        .bind(&job.dow)
        .bind(&job.mailto)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete_cron_job(&mut self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM cron_jobs WHERE id = ?")
            .bind(id as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn next_cron_id(&mut self) -> Result<i64> {
        let row: (Option<i64>,) = sqlx::query_as("SELECT MAX(id) FROM cron_jobs")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.0.unwrap_or(0) as i64 + 1)
    }

    async fn set_cron_enabled(&mut self, id: i64, enabled: bool) -> Result<()> {
        sqlx::query("UPDATE cron_jobs SET enabled = ? WHERE id = ?")
            .bind(enabled)
            .bind(id as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
