use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    action::{Action, Screen},
    components::Component,
    config::Config,
    tui::Event,
};

mod detail;
use detail::DetailPopup;

#[derive(Debug, Clone)]
pub struct CronJob {
    pub schedule: String,
    pub command: String,
    pub description: String,
}

enum CronJobsMode {
    List,
    Detail,
}

pub struct CronJobs {
    jobs: Vec<CronJob>,
    selected: usize,
    mode: CronJobsMode,
}

impl CronJobs {
    pub fn new() -> Self {
        Self {
            jobs: vec![
                CronJob {
                    schedule: "0 * * * *".into(),
                    command: "/usr/bin/backup.sh".into(),
                    description: "Hourly backup".into(),
                },
                CronJob {
                    schedule: "*/5 * * * *".into(),
                    command: "/usr/bin/healthcheck.sh".into(),
                    description: "Health check every 5 min".into(),
                },
                CronJob {
                    schedule: "0 2 * * *".into(),
                    command: "/usr/bin/cleanup.sh".into(),
                    description: "Daily cleanup at 2am".into(),
                },
            ],
            selected: 0,
            mode: CronJobsMode::List,
        }
    }
}

impl Default for CronJobs {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for CronJobs {
    fn screen(&self) -> Screen {
        Screen::CronJobs
    }

    fn register_action_handler(&mut self, _tx: UnboundedSender<Action>) -> color_eyre::Result<()> {
        Ok(())
    }

    fn register_config_handler(&mut self, _config: Config) -> color_eyre::Result<()> {
        Ok(())
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<Option<Action>> {
        match self.mode {
            CronJobsMode::List => match key.code {
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected = (self.selected + 1) % self.jobs.len();
                    Ok(None)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if self.selected == 0 {
                        self.selected = self.jobs.len() - 1;
                    } else {
                        self.selected -= 1;
                    }
                    Ok(None)
                }
                KeyCode::Enter => {
                    self.mode = CronJobsMode::Detail;
                    Ok(None)
                }
                KeyCode::Esc | KeyCode::Char('q') => Ok(Some(Action::NavigateBack)),
                _ => Ok(None),
            },
            CronJobsMode::Detail => match key.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.mode = CronJobsMode::List;
                    Ok(None)
                }
                _ => Ok(None),
            },
        }
    }

    fn handle_events(&mut self, event: Option<Event>) -> color_eyre::Result<Option<Action>> {
        if let Some(Event::Key(key)) = event {
            return self.handle_key_event(key);
        }
        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        // ── List ─────────────────────────────────────────────────────────────
        let items: Vec<ListItem> = self
            .jobs
            .iter()
            .enumerate()
            .map(|(i, job)| {
                let style = if i == self.selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                ListItem::new(vec![
                    Line::from(Span::styled(
                        format!(" {} — {}", job.schedule, job.command),
                        style,
                    )),
                    Line::from(Span::styled(
                        format!("   {}", job.description),
                        Style::default().fg(Color::DarkGray),
                    )),
                    Line::from(""),
                ])
            })
            .collect();

        let mut list_state = ListState::default();
        list_state.select(Some(self.selected));

        let list = List::new(items).block(
            Block::default()
                .title(" Cron Jobs ")
                .title_alignment(Alignment::Center)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_stateful_widget(list, area, &mut list_state);

        // ── Popup (only in Detail mode) ───────────────────────────────────────
        if let CronJobsMode::Detail = self.mode {
            if let Some(job) = self.jobs.get(self.selected) {
                DetailPopup::draw(frame, area, job);
            }
        }

        Ok(())
    }
}
