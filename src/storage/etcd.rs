use async_trait::async_trait;
use color_eyre::Result;
use std::collections::HashMap;
use tokio::process::Command;

use crate::models::CronJob;
use crate::storage::Storage;

pub struct EtcdStorage {
    prefix: String,
}

impl EtcdStorage {
    pub async fn new(_endpoint: &str, prefix: &str) -> Result<Self> {
        // verify etcdctl works
        Command::new("etcdctl").arg("ls").arg("/").output().await?;
        tracing::info!("etcdctl available, using prefix '{}'", prefix);
        Ok(Self {
            prefix: prefix.to_string(),
        })
    }

    async fn etcd_get(&self, key: &str) -> Result<Option<String>> {
        let out = Command::new("etcdctl").arg("get").arg(key).output().await?;
        if out.status.success() {
            Ok(Some(
                String::from_utf8_lossy(&out.stdout).trim().to_string(),
            ))
        } else {
            Ok(None)
        }
    }

    async fn etcd_set(&self, key: &str, value: &str) -> Result<()> {
        Command::new("etcdctl")
            .arg("set")
            .arg(key)
            .arg(value)
            .output()
            .await?;
        Ok(())
    }

    async fn etcd_rm(&self, key: &str, recursive: bool) -> Result<()> {
        let mut cmd = Command::new("etcdctl");
        cmd.arg("rm");
        if recursive {
            cmd.arg("--recursive");
        }
        cmd.arg(key).output().await?;
        Ok(())
    }

    async fn etcd_ls_recursive(&self, path: &str) -> Result<Vec<(String, String)>> {
        let script = format!(
            r#"for k in $(etcdctl ls --recursive -p {path} | grep -v '/$'); do
             v=$(etcdctl get "$k")
             echo "$k=$v"
           done"#,
            path = path
        );

        let out = Command::new("sh").arg("-c").arg(&script).output().await?;

        let mut results = Vec::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Some((key, value)) = line.split_once('=') {
                results.push((key.to_string(), value.to_string()));
            }
        }
        Ok(results)
    }
}

#[async_trait]
impl Storage for EtcdStorage {
    async fn list_cron_jobs(&mut self) -> Result<Vec<CronJob>> {
        let entries = self.etcd_ls_recursive(&self.prefix).await?;

        let mut jobs: HashMap<i64, HashMap<String, String>> = HashMap::new();
        for (key, value) in entries {
            // key: /cron/1/name
            let parts: Vec<&str> = key.trim_start_matches('/').split('/').collect();
            if parts.len() == 3 {
                if let Ok(id) = parts[1].parse::<i64>() {
                    jobs.entry(id)
                        .or_default()
                        .insert(parts[2].to_string(), value);
                }
            }
        }

        let mut result: Vec<CronJob> = jobs
            .into_iter()
            .map(|(id, fields)| CronJob {
                id,
                name: fields.get("name").cloned().unwrap_or_default(),
                command: fields.get("command").cloned().unwrap_or_default(),
                min: fields.get("min").cloned().unwrap_or_else(|| "*".into()),
                hour: fields.get("hour").cloned().unwrap_or_else(|| "*".into()),
                dom: fields.get("dom").cloned().unwrap_or_else(|| "*".into()),
                mon: fields.get("mon").cloned().unwrap_or_else(|| "*".into()),
                dow: fields.get("dow").cloned().unwrap_or_else(|| "*".into()),
                enabled: fields.get("enabled").map(|v| v == "1").unwrap_or(false),
                mailto: fields.get("mailto").cloned(),
            })
            .collect();

        result.sort_by_key(|j| j.id);
        Ok(result)
    }

    async fn get_cron_job(&mut self, id: i64) -> Result<Option<CronJob>> {
        let base = format!("{}/{}", self.prefix, id);
        let name = self.etcd_get(&format!("{}/name", base)).await?;
        if name.is_none() {
            return Ok(None);
        }
        Ok(Some(CronJob {
            id,
            name: name.unwrap_or_default(),
            command: self
                .etcd_get(&format!("{}/command", base))
                .await?
                .unwrap_or_default(),
            min: self
                .etcd_get(&format!("{}/min", base))
                .await?
                .unwrap_or_else(|| "*".into()),
            hour: self
                .etcd_get(&format!("{}/hour", base))
                .await?
                .unwrap_or_else(|| "*".into()),
            dom: self
                .etcd_get(&format!("{}/dom", base))
                .await?
                .unwrap_or_else(|| "*".into()),
            mon: self
                .etcd_get(&format!("{}/mon", base))
                .await?
                .unwrap_or_else(|| "*".into()),
            dow: self
                .etcd_get(&format!("{}/dow", base))
                .await?
                .unwrap_or_else(|| "*".into()),
            enabled: self
                .etcd_get(&format!("{}/enabled", base))
                .await?
                .map(|v| v == "1")
                .unwrap_or(false),
            mailto: self.etcd_get(&format!("{}/mailto", base)).await?,
        }))
    }

    async fn save_cron_job(&mut self, job: &CronJob) -> Result<()> {
        let base = format!("{}/{}", self.prefix, job.id);
        self.etcd_set(&format!("{}/name", base), &job.name).await?;
        self.etcd_set(&format!("{}/command", base), &job.command)
            .await?;
        self.etcd_set(&format!("{}/min", base), &job.min).await?;
        self.etcd_set(&format!("{}/hour", base), &job.hour).await?;
        self.etcd_set(&format!("{}/dom", base), &job.dom).await?;
        self.etcd_set(&format!("{}/mon", base), &job.mon).await?;
        self.etcd_set(&format!("{}/dow", base), &job.dow).await?;
        self.etcd_set(
            &format!("{}/enabled", base),
            if job.enabled { "1" } else { "0" },
        )
        .await?;
        if let Some(mailto) = &job.mailto {
            self.etcd_set(&format!("{}/mailto", base), mailto).await?;
        }
        Ok(())
    }

    async fn delete_cron_job(&mut self, id: i64) -> Result<()> {
        self.etcd_rm(&format!("{}/{}", self.prefix, id), true).await
    }

    async fn set_cron_enabled(&mut self, id: i64, enabled: bool) -> Result<()> {
        self.etcd_set(
            &format!("{}/{}/enabled", self.prefix, id),
            if enabled { "1" } else { "0" },
        )
        .await
    }

    async fn next_cron_id(&mut self) -> Result<i64> {
        let entries = self.etcd_ls_recursive(&self.prefix).await?;
        let max_id = entries
            .iter()
            .filter_map(|(key, _)| {
                let parts: Vec<&str> = key.trim_start_matches('/').split('/').collect();
                if parts.len() == 3 {
                    parts[1].parse::<i64>().ok()
                } else {
                    None
                }
            })
            .max()
            .unwrap_or(0);
        Ok(max_id + 1)
    }
}
