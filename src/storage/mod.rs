use async_trait::async_trait;
use color_eyre::Result;

use crate::models::CronJob;
use crate::system_config::{StorageBackend, SystemConfig};

#[async_trait]
pub trait Storage: Send + Sync {
    async fn list_cron_jobs(&mut self) -> Result<Vec<CronJob>>;
    async fn get_cron_job(&mut self, id: i64) -> Result<Option<CronJob>>;
    async fn save_cron_job(&mut self, job: &CronJob) -> Result<()>;
    async fn delete_cron_job(&mut self, id: i64) -> Result<()>;
    async fn next_cron_id(&mut self) -> Result<i64>;
    async fn set_cron_enabled(&mut self, id: i64, enabled: bool) -> Result<()>;
}

pub mod etcd;
pub mod sqlite;

/// Factory — called once at startup in main.rs
pub async fn create(config: &SystemConfig) -> Result<Box<dyn Storage>> {
    match config.storage.backend {
        StorageBackend::Sqlite => {
            let path = config
                .storage
                .sqlite_path
                .as_deref()
                .unwrap_or("/var/lib/mgtools/mgtools.db");
            Ok(Box::new(sqlite::SqliteStorage::new(path).await?) as Box<dyn Storage>)
        }
        // StorageBackend::Etcd => {
        //     let etcd = config
        //         .etcd
        //         .as_ref()
        //         .ok_or_else(|| color_eyre::eyre::eyre!("[etcd] section missing in config"))?;
        //     let endpoints: Vec<&str> = etcd.endpoints.iter().map(|s| s.as_str()).collect();
        //     Ok(
        //         Box::new(etcd::EtcdStorage::new(&endpoints, &etcd.prefix).await?)
        //             as Box<dyn Storage>,
        //     )
        // }
        StorageBackend::Etcd => {
            let etcd = config
                .etcd
                .as_ref()
                .ok_or_else(|| color_eyre::eyre::eyre!("[etcd] section missing in config"))?;
            Ok(
                Box::new(etcd::EtcdStorage::new(&etcd.endpoint, &etcd.prefix).await?)
                    as Box<dyn Storage>,
            )
        }
    }
}
