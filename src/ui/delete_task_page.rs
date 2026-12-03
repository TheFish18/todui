use crate::app::{App, Id};
use std::{cell::RefCell, rc::Rc};
use tui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};

/// The choices offered by the delete confirmation prompt, in display order.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Choice {
    No,
    Yes,
}

const CHOICES: [Choice; 2] = [Choice::No, Choice::Yes];
const HINT: &str = "1/2 or y/n, Enter to select, Esc to cancel";

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Choice::No => "No",
            Choice::Yes => "Yes",
        }
    }
}

/// A modal "are you sure?" prompt shown on top of the task list, in the
/// style of LazyVim's confirm dialog: `1. No` / `2. Yes`, defaulting to No.
pub struct DeleteTaskPage {
    pub task_id: Id,
    pub selected: Choice,
    pub app: Rc<RefCell<App>>,
}

impl DeleteTaskPage {
    pub fn new(app: Rc<RefCell<App>>, task_id: Id) -> Self {
        Self {
            task_id,
            selected: Choice::No,
            app,
        }
    }

    pub fn get_task_name(&self) -> String {
        self.app
            .borrow()
            .get_task(self.task_id)
            .map(|t| t.name.clone())
            .unwrap_or_default()
    }

    pub fn next(&mut self) {
        self.selected = match self.selected {
            Choice::No => Choice::Yes,
            Choice::Yes => Choice::No,
        };
    }

    pub fn prev(&mut self) {
        self.next();
    }

    /// Deletes the task. Call only after the user confirmed.
    pub fn remove_task(&self) {
        self.app.borrow_mut().delete_task(self.task_id);
    }

    fn get_primary_color(&self) -> Color {
        self.app.borrow().settings.colors.primary_color
    }

    pub fn ui(&self, f: &mut Frame, area: Rect) {
        let name = self.get_task_name();
        let question = format!("Delete task '{}'?", name);

        let width = (question.chars().count().max(HINT.len()) as u16 + 6)
            .min(area.width.saturating_sub(4).max(1));
        // Inner text width, used to estimate how many lines the question wraps to.
        let inner_width = width.saturating_sub(4).max(1);
        let question_lines = (question.chars().count() as u16).div_ceil(inner_width).max(1);
        let height = (question_lines + CHOICES.len() as u16 + 5).min(area.height);
        let popup = centered_rect(width, height, area);

        f.render_widget(Clear, popup);
        let primary = self.get_primary_color();
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(primary))
            .title(" Confirm ")
            .title_alignment(Alignment::Center);
        let inner = block.inner(popup);
        f.render_widget(block, popup);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .horizontal_margin(1)
            .constraints([
                Constraint::Length(question_lines),
                Constraint::Length(1),
                Constraint::Length(CHOICES.len() as u16),
                Constraint::Length(1),
                Constraint::Min(0),
            ])
            .split(inner);

        let question = Paragraph::new(question)
            .style(Style::default().add_modifier(Modifier::BOLD))
            .wrap(Wrap { trim: true });
        f.render_widget(question, chunks[0]);

        let choices: Vec<Line> = CHOICES
            .iter()
            .enumerate()
            .map(|(i, choice)| {
                let text = format!("{}. {}", i + 1, choice.label());
                if *choice == self.selected {
                    Line::from(vec![
                        Span::styled("> ", Style::default().fg(primary)),
                        Span::styled(
                            text,
                            Style::default().fg(primary).add_modifier(Modifier::BOLD),
                        ),
                    ])
                } else {
                    Line::from(vec![Span::raw("  "), Span::raw(text)])
                }
            })
            .collect();
        f.render_widget(Paragraph::new(choices), chunks[2]);

        let hint = Paragraph::new(Line::from(Span::styled(
            HINT,
            Style::default().fg(Color::DarkGray),
        )))
        .wrap(Wrap { trim: true });
        f.render_widget(hint, chunks[3]);
    }
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}
