use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

use crate::models::CronJob;

#[derive(Default, PartialEq)]
enum Field {
    #[default]
    Name,
    Command,
    Min,
    Hour,
    Dom,
    Mon,
    Dow,
    Mailto,
}

impl Field {
    fn next(&self) -> Self {
        match self {
            Field::Name => Field::Command,
            Field::Command => Field::Min,
            Field::Min => Field::Hour,
            Field::Hour => Field::Dom,
            Field::Dom => Field::Mon,
            Field::Mon => Field::Dow,
            Field::Dow => Field::Mailto,
            Field::Mailto => Field::Name,
        }
    }

    fn prev(&self) -> Self {
        match self {
            Field::Name => Field::Mailto,
            Field::Command => Field::Name,
            Field::Min => Field::Command,
            Field::Hour => Field::Min,
            Field::Dom => Field::Hour,
            Field::Mon => Field::Dom,
            Field::Dow => Field::Mon,
            Field::Mailto => Field::Dow,
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Field::Name => "Name",
            Field::Command => "Command",
            Field::Min => "Minute  (cron)",
            Field::Hour => "Hour    (cron)",
            Field::Dom => "Day/Month (cron)",
            Field::Mon => "Month   (cron)",
            Field::Dow => "Day/Week (cron)",
            Field::Mailto => "Mailto  (optional)",
        }
    }
}

pub enum AddAction {
    Save(CronJob),
    Cancel,
}

pub struct AddPopup {
    pub name: String,
    pub command: String,
    pub min: String,
    pub hour: String,
    pub dom: String,
    pub mon: String,
    pub dow: String,
    pub mailto: String,
    focused: Field,
    pub error: Option<String>,
}

impl AddPopup {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            command: String::new(),
            min: "*".into(),
            hour: "*".into(),
            dom: "*".into(),
            mon: "*".into(),
            dow: "*".into(),
            mailto: String::new(),
            focused: Field::Name,
            error: None,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Option<AddAction> {
        // clear error on any keypress
        self.error = None;

        match key.code {
            KeyCode::Esc => return Some(AddAction::Cancel),

            KeyCode::Enter => {
                if self.name.is_empty() {
                    self.error = Some("Name is required".into());
                    self.focused = Field::Name;
                    return None;
                }
                if self.command.is_empty() {
                    self.error = Some("Command is required".into());
                    self.focused = Field::Command;
                    return None;
                }
                let job = CronJob {
                    id: 0,
                    name: self.name.clone(),
                    command: self.command.clone(),
                    enabled: true,
                    min: self.min.clone(),
                    hour: self.hour.clone(),
                    dom: self.dom.clone(),
                    mon: self.mon.clone(),
                    dow: self.dow.clone(),
                    mailto: if self.mailto.is_empty() {
                        None
                    } else {
                        Some(self.mailto.clone())
                    },
                };
                return Some(AddAction::Save(job));
            }

            KeyCode::Tab => {
                self.focused = self.focused.next();
            }
            KeyCode::BackTab => {
                self.focused = self.focused.prev();
            }

            KeyCode::Backspace => {
                self.active_field_mut().pop();
            }

            KeyCode::Char(c) => {
                self.active_field_mut().push(c);
            }

            _ => {}
        }
        None
    }

    fn active_field_mut(&mut self) -> &mut String {
        match self.focused {
            Field::Name => &mut self.name,
            Field::Command => &mut self.command,
            Field::Min => &mut self.min,
            Field::Hour => &mut self.hour,
            Field::Dom => &mut self.dom,
            Field::Mon => &mut self.mon,
            Field::Dow => &mut self.dow,
            Field::Mailto => &mut self.mailto,
        }
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let popup_area = centered_rect(65, 85, area);
        frame.render_widget(Clear, popup_area);

        let block = Block::default()
            .title(" Add Cron Job ")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Green));
        frame.render_widget(block, popup_area);

        // Inner layout: one row per field + spacers + error + help
        let inner = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(3), // name
                Constraint::Length(1), // spacer
                Constraint::Length(3), // command
                Constraint::Length(1), // spacer
                Constraint::Length(3), // min
                Constraint::Length(1), // spacer
                Constraint::Length(3), // hour
                Constraint::Length(1), // spacer
                Constraint::Length(3), // dom
                Constraint::Length(1), // spacer
                Constraint::Length(3), // mon
                Constraint::Length(1), // spacer
                Constraint::Length(3), // dow
                Constraint::Length(1), // spacer
                Constraint::Length(3), // mailto
                Constraint::Min(0),    // remaining space
                Constraint::Length(1), // error line
                Constraint::Length(1), // help line
            ])
            .split(popup_area);

        self.draw_field(frame, inner[0], &self.name, &Field::Name);
        self.draw_field(frame, inner[2], &self.command, &Field::Command);
        self.draw_field(frame, inner[4], &self.min, &Field::Min);
        self.draw_field(frame, inner[6], &self.hour, &Field::Hour);
        self.draw_field(frame, inner[8], &self.dom, &Field::Dom);
        self.draw_field(frame, inner[10], &self.mon, &Field::Mon);
        self.draw_field(frame, inner[12], &self.dow, &Field::Dow);
        self.draw_field(frame, inner[14], &self.mailto, &Field::Mailto);

        // Error line
        if let Some(err) = &self.error {
            let error = Paragraph::new(Span::styled(
                format!(" ⚠ {}", err),
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center);
            frame.render_widget(error, inner[16]);
        }

        // Help line
        let help = Paragraph::new(Line::from(vec![
            Span::styled(
                " Tab ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("next  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                " Shift+Tab ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("prev  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                " Enter ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("save  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                " Esc ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("cancel", Style::default().fg(Color::DarkGray)),
        ]))
        .alignment(Alignment::Center);
        frame.render_widget(help, inner[17]);
    }

    fn draw_field(&self, frame: &mut Frame, area: Rect, value: &str, field: &Field) {
        let focused = &self.focused == field;

        let border_style = if focused {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        let label_style = if focused {
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        // Append underscore cursor when focused
        let display = if focused {
            format!("{}_", value)
        } else {
            value.to_string()
        };

        let paragraph = Paragraph::new(display)
            .style(Style::default().fg(Color::White))
            .block(
                Block::default()
                    .title(Span::styled(format!(" {} ", field.label()), label_style))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(border_style),
            );
        frame.render_widget(paragraph, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
