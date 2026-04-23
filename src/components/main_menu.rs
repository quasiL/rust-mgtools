use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    action::{Action, Screen},
    components::Component,
    config::Config,
    tui::Event,
};

const MENU_ITEMS: &[(&str, &str, Screen)] = &[
    (
        "⏰ Cron Jobs",
        "Manage scheduled cron jobs",
        Screen::CronJobs,
    ),
    ("🐬 MySQL", "Configure MySQL connections", Screen::Mysql),
];

pub struct MainMenu {
    selected: usize,
    action_tx: Option<UnboundedSender<Action>>,
}

impl Default for MainMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl MainMenu {
    pub fn new() -> Self {
        Self {
            selected: 0,
            action_tx: None,
        }
    }

    fn next(&mut self) {
        self.selected = (self.selected + 1) % MENU_ITEMS.len();
    }

    fn previous(&mut self) {
        if self.selected == 0 {
            self.selected = MENU_ITEMS.len() - 1;
        } else {
            self.selected -= 1;
        }
    }

    fn select(&self) -> Option<Action> {
        MENU_ITEMS
            .get(self.selected)
            .map(|(_, _, screen)| Action::NavigateTo(screen.clone()))
    }
}

impl Component for MainMenu {
    fn screen(&self) -> Screen {
        Screen::MainMenu
    }

    fn register_action_handler(&mut self, tx: UnboundedSender<Action>) -> color_eyre::Result<()> {
        self.action_tx = Some(tx);
        Ok(())
    }

    fn register_config_handler(&mut self, _config: Config) -> color_eyre::Result<()> {
        Ok(())
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<Option<Action>> {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.next();
                Ok(None)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.previous();
                Ok(None)
            }
            KeyCode::Enter => Ok(self.select()),
            KeyCode::Char('q') => Ok(Some(Action::Quit)),
            _ => Ok(None),
        }
    }

    fn handle_events(&mut self, event: Option<Event>) -> color_eyre::Result<Option<Action>> {
        if let Some(Event::Key(key)) = event {
            return self.handle_key_event(key);
        }
        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> color_eyre::Result<()> {
        // Split into vertical sections: title / menu / footer
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5), // title
                Constraint::Min(0),    // menu list
                Constraint::Length(3), // footer / help
            ])
            .split(area);

        // ── Title ────────────────────────────────────────────────────────────
        let title = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                " mgtools ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "Server Management Tools",
                Style::default().fg(Color::DarkGray),
            )),
        ])
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(Color::DarkGray)),
        );
        frame.render_widget(title, chunks[0]);

        // ── Menu list ────────────────────────────────────────────────────────
        // Center the list horizontally
        let list_area = center_horizontal(chunks[1], 40);

        let items: Vec<ListItem> = MENU_ITEMS
            .iter()
            .enumerate()
            .map(|(i, (label, desc, _))| {
                if i == self.selected {
                    ListItem::new(vec![
                        Line::from(Span::styled(
                            format!(" {} ", label),
                            Style::default()
                                .fg(Color::Black)
                                .bg(Color::Cyan)
                                .add_modifier(Modifier::BOLD),
                        )),
                        Line::from(Span::styled(
                            format!("   {}", desc),
                            Style::default().fg(Color::Cyan),
                        )),
                        Line::from(""),
                    ])
                } else {
                    ListItem::new(vec![
                        Line::from(Span::styled(
                            format!(" {} ", label),
                            Style::default().fg(Color::White),
                        )),
                        Line::from(Span::styled(
                            format!("   {}", desc),
                            Style::default().fg(Color::DarkGray),
                        )),
                        Line::from(""),
                    ])
                }
            })
            .collect();

        let mut list_state = ListState::default();
        list_state.select(Some(self.selected));

        let list = List::new(items).block(
            Block::default()
                .borders(Borders::NONE)
                .padding(ratatui::widgets::Padding::vertical(1)),
        );

        frame.render_stateful_widget(list, list_area, &mut list_state);

        // ── Footer / help bar ────────────────────────────────────────────────
        let footer = Paragraph::new(Line::from(vec![
            Span::styled(
                " ↑↓ / jk ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("navigate  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                " Enter ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("select  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                " q ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("quit", Style::default().fg(Color::DarkGray)),
        ]))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(Color::DarkGray)),
        );
        frame.render_widget(footer, chunks[2]);

        Ok(())
    }
}

/// Centers a rect of fixed `width` inside `area` horizontally.
fn center_horizontal(area: Rect, width: u16) -> Rect {
    let width = width.min(area.width);
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    Rect {
        x,
        y: area.y,
        width,
        height: area.height,
    }
}
