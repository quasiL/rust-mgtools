use async_trait::async_trait;
use color_eyre::Result;
use etcd_client::{Client, DeleteOptions, GetOptions};

use super::Storage;
use crate::models::CronJob;

pub struct EtcdStorage {
    client: Client,
    prefix: String,
}

impl EtcdStorage {
    pub async fn new(endpoints: &[&str], prefix: &str) -> Result<Self> {
        let client = Client::connect(endpoints, None).await?;
        Ok(Self {
            client,
            prefix: prefix.to_string(),
        })
    }

    fn key(&self, path: &str) -> String {
        format!("{}/cron/{}", self.prefix, path)
    }

    async fn etcd_get(&mut self, path: &str) -> Result<Option<String>> {
        let resp = self.client.get(self.key(path), None).await?;
        Ok(resp
            .kvs()
            .first()
            .map(|kv| kv.value_str().unwrap_or("").to_string()))
    }

    async fn etcd_set(&mut self, path: &str, value: &str) -> Result<()> {
        self.client.put(self.key(path), value, None).await?;
        Ok(())
    }
}

#[async_trait]
impl Storage for EtcdStorage {
    // Mirrors: etcdctl ls "/cron" | sed 's#.*/##'
    async fn list_cron_jobs(&mut self) -> Result<Vec<CronJob>> {
        // Fetch all keys under /cron/ with prefix option
        let prefix = format!("{}/cron/", self.prefix);
        let opts = GetOptions::new().with_prefix();
        let resp = self.client.get(prefix.clone(), Some(opts)).await?;

        // Collect unique IDs — same as bash's `etcdctl ls /cron | sed 's#.*/##'`
        // Keys look like: /cron/1/name, /cron/1/command, /cron/2/name ...
        let mut ids: Vec<i64> = resp
            .kvs()
            .iter()
            .filter_map(|kv| {
                let key = kv.key_str().ok()?;
                // Strip prefix, split "/cron/{id}/field" → take id segment
                let stripped = key.strip_prefix(&prefix)?;
                let id_str = stripped.split('/').next()?;
                id_str.parse::<i64>().ok()
            })
            .collect::<std::collections::HashSet<_>>() // deduplicate
            .into_iter()
            .collect();

        ids.sort();

        // For each ID, fetch all fields — mirrors etcdget calls in bash menu
        let mut jobs = Vec::new();
        for id in ids {
            if let Some(job) = self.get_cron_job(id).await? {
                jobs.push(job);
            }
        }

        Ok(jobs)
    }

    // Mirrors: etcdctl get /cron/$number/name etc.
    async fn get_cron_job(&mut self, id: i64) -> Result<Option<CronJob>> {
        // If name doesn't exist, this ID doesn't exist
        let name = match self.etcd_get(&format!("{}/name", id)).await? {
            Some(v) if !v.is_empty() => v,
            _ => return Ok(None),
        };

        Ok(Some(CronJob {
            id,
            name,
            command: self
                .etcd_get(&format!("{}/command", id))
                .await?
                .unwrap_or_default(),
            enabled: self
                .etcd_get(&format!("{}/enabled", id))
                .await?
                .map(|v| v == "1")
                .unwrap_or(false),
            min: self
                .etcd_get(&format!("{}/min", id))
                .await?
                .unwrap_or_else(|| "*".into()),
            hour: self
                .etcd_get(&format!("{}/hour", id))
                .await?
                .unwrap_or_else(|| "*".into()),
            dom: self
                .etcd_get(&format!("{}/dom", id))
                .await?
                .unwrap_or_else(|| "*".into()),
            mon: self
                .etcd_get(&format!("{}/mon", id))
                .await?
                .unwrap_or_else(|| "*".into()),
            dow: self
                .etcd_get(&format!("{}/dow", id))
                .await?
                .unwrap_or_else(|| "*".into()),
            mailto: self
                .etcd_get(&format!("{}/mailto", id))
                .await?
                .filter(|v| !v.is_empty()),
        }))
    }

    // Mirrors: etcdset "$NEXTNUM/name" etc. in cronjob_menu "new" branch
    async fn save_cron_job(&mut self, job: &CronJob) -> Result<()> {
        let id = job.id;
        // Replaces spaces with escaped spaces like bash's sed 's/\\ /_/g' in reverse
        self.etcd_set(&format!("{}/name", id), &job.name).await?;
        self.etcd_set(&format!("{}/command", id), &job.command)
            .await?;
        self.etcd_set(
            &format!("{}/enabled", id),
            if job.enabled { "1" } else { "0" },
        )
        .await?;
        self.etcd_set(&format!("{}/min", id), &job.min).await?;
        self.etcd_set(&format!("{}/hour", id), &job.hour).await?;
        self.etcd_set(&format!("{}/dom", id), &job.dom).await?;
        self.etcd_set(&format!("{}/mon", id), &job.mon).await?;
        self.etcd_set(&format!("{}/dow", id), &job.dow).await?;
        if let Some(mailto) = &job.mailto {
            self.etcd_set(&format!("{}/mailto", id), mailto).await?;
        }
        Ok(())
    }

    // Mirrors: NEXTNUM=$(( $(etcdctl ls "/cron" | sort -nr | head -n1) + 1 ))
    async fn next_cron_id(&mut self) -> Result<i64> {
        let jobs = self.list_cron_jobs().await?;
        let max = jobs.iter().map(|j| j.id).max().unwrap_or(0);
        Ok(max + 1)
    }

    // Mirrors: etcdctl rm -r /$APP/$CRONNUM
    async fn delete_cron_job(&mut self, id: i64) -> Result<()> {
        let prefix = format!("{}/cron/{}/", self.prefix, id);
        let opts = DeleteOptions::new().with_prefix();
        self.client.delete(prefix, Some(opts)).await?;
        Ok(())
    }

    // Mirrors: etcdset "$CRONNUM/enabled" $NEWSTATUS
    async fn set_cron_enabled(&mut self, id: i64, enabled: bool) -> Result<()> {
        self.etcd_set(&format!("{}/enabled", id), if enabled { "1" } else { "0" })
            .await?;
        Ok(())
    }
}
