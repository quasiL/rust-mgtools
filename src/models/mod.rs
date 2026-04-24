use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Eq, PartialEq)]
pub struct CronJob {
    pub id: i64,
    pub name: String,
    pub command: String,
    pub enabled: bool,
    pub min: String,
    pub hour: String,
    pub dom: String,
    pub mon: String,
    pub dow: String,
    pub mailto: Option<String>,
}
