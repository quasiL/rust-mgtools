use color_eyre::eyre::{Context, Result, eyre};
use serde::{Deserialize, Serialize};
use std::path::Path;

const CONFIG_PATH: &str = "/etc/mgtools/config.toml";
const FALLBACK_PATH: &str = "./config.toml"; // for local dev

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SystemConfig {
    pub storage: StorageConfig,
    pub etcd: Option<EtcdConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StorageConfig {
    pub backend: StorageBackend,
    pub sqlite_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum StorageBackend {
    Sqlite,
    Etcd,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EtcdConfig {
    //pub endpoints: Vec<String>,
    pub endpoint: String,
    pub prefix: String,
}

impl SystemConfig {
    pub fn load() -> Result<Self> {
        // Try /etc/mgtools/config.toml first, fall back to ./config.toml for dev
        let path = if Path::new(CONFIG_PATH).exists() {
            CONFIG_PATH
        } else if Path::new(FALLBACK_PATH).exists() {
            FALLBACK_PATH
        } else {
            return Err(eyre!(
                "No config file found. Expected at {} or {}",
                CONFIG_PATH,
                FALLBACK_PATH
            ));
        };

        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config from {}", path))?;

        let config: SystemConfig = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config at {}", path))?;

        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        match self.storage.backend {
            StorageBackend::Sqlite => {
                if self.storage.sqlite_path.is_none() {
                    return Err(eyre!(
                        "storage.sqlite_path is required when backend = \"sqlite\""
                    ));
                }
            }
            StorageBackend::Etcd => match &self.etcd {
                None => return Err(eyre!("[etcd] section is required when backend = \"etcd\"")),
                Some(etcd) if etcd.endpoint.is_empty() => {
                    return Err(eyre!("etcd.endpoints must not be empty"));
                }
                _ => {}
            },
        }
        Ok(())
    }
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            storage: StorageConfig {
                backend: StorageBackend::Sqlite,
                sqlite_path: Some("/var/lib/mgtools/mgtools.db".into()),
            },
            etcd: None,
        }
    }
}
