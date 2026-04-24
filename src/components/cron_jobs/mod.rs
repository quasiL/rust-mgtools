mod add;
mod detail;

use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Rect, Size},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState},
};
use tokio::sync::{Mutex, mpsc::UnboundedSender};

use crate::{
    action::{Action, Screen},
    components::Component,
    config::Config,
    models::CronJob,
    storage::Storage,
    system_config::SystemConfig,
    tui::Event,
};

use add::{AddAction, AddPopup};
use detail::DetailPopup;

enum CronJobsMode {
    List,
    Detail,
    Add,
}

pub struct CronJobs {
    storage: Arc<Mutex<Box<dyn Storage>>>,
    jobs: Vec<CronJob>,
    selected: usize,
    mode: CronJobsMode,
    system_config: SystemConfig,
    action_tx: Option<UnboundedSender<Action>>,
    add_popup: AddPopup,
}

impl CronJobs {
    pub fn new(system_config: SystemConfig, storage: Arc<Mutex<Box<dyn Storage>>>) -> Self {
        Self {
            storage,
            jobs: vec![],
            selected: 0,
            mode: CronJobsMode::List,
            system_config,
            action_tx: None,
            add_popup: AddPopup::new(),
        }
    }

    fn send(&self, action: Action) {
        if let Some(tx) = &self.action_tx {
            let _ = tx.send(action);
        }
    }
}

impl Component for CronJobs {
    fn screen(&self) -> Screen {
        Screen::CronJobs
    }

    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> color_eyre::Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, _config: Config) -> color_eyre::Result<()> {
        Ok(())
    }

    fn init(&mut self, _area: Size) -> color_eyre::Result<()> {
        self.send(Action::LoadCronJobs);
        Ok(())
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<Option<Action>> {
        match self.mode {
            CronJobsMode::List => match key.code {
                KeyCode::Down | KeyCode::Char('j') => {
                    if !self.jobs.is_empty() {
                        self.selected = (self.selected + 1) % self.jobs.len();
                    }
                    Ok(None)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if !self.jobs.is_empty() {
                        if self.selected == 0 {
                            self.selected = self.jobs.len() - 1;
                        } else {
                            self.selected -= 1;
                        }
                    }
                    Ok(None)
                }
                KeyCode::Enter => {
                    if !self.jobs.is_empty() {
                        self.mode = CronJobsMode::Detail;
                    }
                    Ok(None)
                }
                KeyCode::Char('n') => {
                    self.add_popup = AddPopup::new();
                    self.mode = CronJobsMode::Add;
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

            CronJobsMode::Add => {
                if let Some(result) = self.add_popup.handle_key(key) {
                    match result {
                        AddAction::Cancel => {
                            self.mode = CronJobsMode::List;
                        }
                        AddAction::Save(job) => {
                            self.send(Action::SaveCronJob(job));
                            self.mode = CronJobsMode::List;
                        }
                    }
                }
                Ok(None)
            }
        }
    }

    fn handle_events(&mut self, event: Option<Event>) -> color_eyre::Result<Option<Action>> {
        if let Some(Event::Key(key)) = event {
            return self.handle_key_event(key);
        }
        Ok(None)
    }

    fn update(&mut self, action: Action) -> color_eyre::Result<Option<Action>> {
        match action {
            Action::NavigateTo(Screen::CronJobs) => {
                self.send(Action::LoadCronJobs);
                Ok(None)
            }
            Action::LoadCronJobs => {
                let storage = Arc::clone(&self.storage);
                let tx = self.action_tx.clone().unwrap();
                tokio::spawn(async move {
                    let mut s = storage.lock().await;
                    match s.list_cron_jobs().await {
                        Ok(jobs) => {
                            let _ = tx.send(Action::CronJobsLoaded(jobs));
                        }
                        Err(e) => {
                            let _ = tx.send(Action::Error(e.to_string()));
                        }
                    }
                });
                Ok(None)
            }

            Action::CronJobsLoaded(jobs) => {
                self.jobs = jobs;
                // Keep selection in bounds after reload
                if !self.jobs.is_empty() && self.selected >= self.jobs.len() {
                    self.selected = self.jobs.len() - 1;
                }
                Ok(None)
            }

            Action::SaveCronJob(mut job) => {
                let storage = Arc::clone(&self.storage);
                let tx = self.action_tx.clone().unwrap();
                tokio::spawn(async move {
                    let mut s = storage.lock().await;
                    // Assign real id before saving
                    match s.next_cron_id().await {
                        Ok(id) => {
                            job.id = id;
                            match s.save_cron_job(&job).await {
                                Ok(_) => {
                                    let _ = tx.send(Action::LoadCronJobs);
                                }
                                Err(e) => {
                                    let _ = tx.send(Action::Error(e.to_string()));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Action::Error(e.to_string()));
                        }
                    }
                });
                Ok(None)
            }

            _ => Ok(None),
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        // ── List ──────────────────────────────────────────────────────────────
        let items: Vec<ListItem> = self
            .jobs
            .iter()
            .enumerate()
            .map(|(i, job)| {
                let schedule = format!(
                    "{} {} {} {} {}",
                    job.min, job.hour, job.dom, job.mon, job.dow
                );
                let selected = i == self.selected;
                let row_style = if selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                let enabled_indicator = if job.enabled {
                    Span::styled(
                        "● ",
                        Style::default().fg(if selected { Color::Black } else { Color::Green }),
                    )
                } else {
                    Span::styled(
                        "○ ",
                        Style::default().fg(if selected {
                            Color::Black
                        } else {
                            Color::DarkGray
                        }),
                    )
                };

                ListItem::new(vec![
                    Line::from(vec![
                        enabled_indicator,
                        Span::styled(format!("{} — {}", schedule, job.command), row_style),
                    ]),
                    Line::from(Span::styled(
                        format!("   {}", job.name),
                        Style::default().fg(Color::DarkGray),
                    )),
                    Line::from(""),
                ])
            })
            .collect();

        let mut list_state = ListState::default();
        list_state.select(Some(self.selected));

        // Show empty state message when no jobs
        let list = if self.jobs.is_empty() {
            List::new(vec![ListItem::new(Line::from(Span::styled(
                "  No cron jobs yet. Press n to add one.",
                Style::default().fg(Color::DarkGray),
            )))])
        } else {
            List::new(items)
        };

        let list = list.block(
            Block::default()
                .title(" Cron Jobs   [n] add  [Enter] detail  [q] back ")
                .title_alignment(Alignment::Center)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Cyan)),
        );

        frame.render_stateful_widget(list, area, &mut list_state);

        // ── Popups ────────────────────────────────────────────────────────────
        match &self.mode {
            CronJobsMode::Detail => {
                if let Some(job) = self.jobs.get(self.selected) {
                    DetailPopup::draw(frame, area, job);
                }
            }
            CronJobsMode::Add => {
                self.add_popup.draw(frame, area);
            }
            CronJobsMode::List => {}
        }

        Ok(())
    }
}
