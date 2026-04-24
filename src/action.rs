use crate::models::CronJob;
use serde::{Deserialize, Serialize};
use strum::Display;

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
pub enum Action {
    Tick,
    Render,
    Resize(u16, u16),
    Suspend,
    Resume,
    Quit,
    ClearScreen,
    Error(String),
    Help,
    NavigateTo(Screen),
    NavigateBack,
    LoadCronJobs,
    CronJobsLoaded(Vec<CronJob>),
    SaveCronJob(CronJob),
}

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize, Copy)]
pub enum Screen {
    MainMenu,
    CronJobs,
    Mysql,
}
