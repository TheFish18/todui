use crate::{app::App, configuration::KeyBindings, key, task_form::TaskForm};
use std::{cell::RefCell, rc::Rc};
use tui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame,
};
use unicode_width::UnicodeWidthStr;

use super::{InputMode, Page};

pub struct TaskPage {
    pub task_form: TaskForm,
    pub input_mode: InputMode,
    pub editing_task: Option<usize>,
    pub current_idx: usize,
    pub num_fields: usize,
    pub error: Option<String>,
    pub app: Rc<RefCell<App>>,
}

impl TaskPage {
    pub fn new(app: Rc<RefCell<App>>) -> TaskPage {
        TaskPage {
            task_form: TaskForm::default(),
            input_mode: InputMode::Normal,
            current_idx: 0,
            error: None,
            num_fields: 7,
            editing_task: None,
            app,
        }
    }

    pub fn new_from_task(app: Rc<RefCell<App>>, task_id: usize) -> TaskPage {
        let task = app.borrow().get_task(task_id).unwrap().clone();
        let task_form = TaskForm::from_task(&task, &app.borrow().settings);

        TaskPage {
            task_form,
            input_mode: InputMode::Normal,
            current_idx: 0,
            error: None,
            num_fields: 7,
            editing_task: Some(task_id),
            app,
        }
    }

    pub fn next_field(&mut self) {
        if self.current_idx < self.num_fields - 1 {
            self.current_idx += 1;
        }
    }

    pub fn prev_field(&mut self) {
        if self.current_idx > 0 {
            self.current_idx -= 1;
        }
    }

    /// Field order: name, date, priority, repeats, group, description, url
    fn field_mut(&mut self, idx: usize) -> Option<&mut String> {
        let f = &mut self.task_form;
        match idx {
            0 => Some(&mut f.name),
            1 => Some(&mut f.date),
            2 => Some(&mut f.priority),
            3 => Some(&mut f.repeats),
            4 => Some(&mut f.group),
            5 => Some(&mut f.description),
            6 => Some(&mut f.url),
            _ => None,
        }
    }

    fn field(&self, idx: usize) -> &str {
        let f = &self.task_form;
        match idx {
            0 => &f.name,
            1 => &f.date,
            2 => &f.priority,
            3 => &f.repeats,
            4 => &f.group,
            5 => &f.description,
            6 => &f.url,
            _ => "",
        }
    }

    pub fn add_char(&mut self, c: char) {
        if let Some(field) = self.field_mut(self.current_idx) {
            field.push(c);
        }
    }

    pub fn remove_char(&mut self) {
        if let Some(field) = self.field_mut(self.current_idx) {
            field.pop();
        }
    }

    pub fn submit(&mut self) -> bool {
        let mut app = self.app.borrow_mut();
        let settings = &app.settings;
        let form_result = self.task_form.submit(settings);
        match form_result {
            Ok(new_task) => {
                if let Some(task_id) = self.editing_task {
                    app.delete_task(task_id);
                }
                app.add_task(new_task);
                true
            }
            Err(e) => {
                self.error = Some(e.to_string());
                false
            }
        }
    }

    fn border_style(&self, idx: usize) -> Style {
        if self.current_idx == idx && self.input_mode == InputMode::Insert {
            Style::default().fg(self.get_primary_color())
        } else {
            Style::default()
        }
    }

    fn get_date_hint(&self) -> String {
        let date_hint = self
            .app
            .borrow()
            .settings
            .date_formats
            .input_date_hint
            .clone();
        let datetime_hint = self
            .app
            .borrow()
            .settings
            .date_formats
            .input_datetime_hint
            .clone();
        format!("{} or {}", date_hint, datetime_hint)
    }

    fn get_keybind_hint(&self) -> Line<'_> {
        let color = self.get_secondary_color();
        let kb = &self.app.borrow().settings.keybindings;
        let i = key!(kb.enter_insert_mode, color);
        let q = key!(kb.quit, color);
        let j = key!(kb.down, color);
        let k = key!(kb.up, color);
        let enter = key!(kb.save_changes, color);
        let esc = key!(kb.enter_normal_mode, color);
        let b = key!(kb.go_back, color);

        Line::from(vec![
            Span::raw("Press "),
            i,
            Span::raw(" to enter insert mode, "),
            q,
            Span::raw(" to quit, "),
            k,
            Span::raw(" and "),
            j,
            Span::raw(" to move up and down, "),
            enter,
            Span::raw(" to save, "),
            esc,
            Span::raw(" to exit input mode, and "),
            b,
            Span::raw(" to go back to the main screen. (*) Fields are required."),
        ])
    }

    pub fn get_primary_color(&self) -> Color {
        self.app.borrow().settings.colors.primary_color
    }

    pub fn get_secondary_color(&self) -> Color {
        self.app.borrow().settings.colors.secondary_color
    }
}

impl Page for TaskPage {
    fn ui(&self, f: &mut Frame, area: Rect, focused: bool) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints(
                [
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(3),
                ]
                .as_ref(),
            )
            .split(area);

        // Draw border around area
        let border_style = match focused {
            true => Style::default().fg(self.get_primary_color()),
            false => Style::default(),
        };
        let border_type = match focused {
            true => BorderType::Thick,
            false => BorderType::Plain,
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .title("Task")
            .border_style(border_style)
            .border_type(border_type);
        f.render_widget(block, area);

        // Keybinds description paragraph
        let keybinds = Paragraph::new(self.get_keybind_hint())
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        f.render_widget(keybinds, chunks[0]);

        let titles = [
            "Name (*)".to_string(),
            format!("Date ({})", self.get_date_hint()),
            "Priority (1 = highest ... 3 = lowest, empty = none)".to_string(),
            "Repeats (Never | Daily | Weekly | Monthly | Yearly | Mon,Tue,Wed,Thu,Fri,Sat,Sun)"
                .to_string(),
            "Group".to_string(),
            "Description".to_string(),
            "URL".to_string(),
        ];
        for (idx, title) in titles.into_iter().enumerate() {
            let input = Paragraph::new(Text::from(self.field(idx).to_string()))
                .style(self.border_style(idx))
                .block(Block::default().borders(Borders::ALL).title(title));
            f.render_widget(input, chunks[idx + 1]);
        }

        // Place cursor
        if focused && self.current_idx < self.num_fields {
            let chunk = chunks[self.current_idx + 1];
            f.set_cursor_position((
                chunk.x + self.field(self.current_idx).width() as u16 + 1,
                chunk.y + 1,
            ));
        }

        // Error message
        if let Some(error) = &self.error {
            let error = Paragraph::new(Text::from(error.to_owned()))
                .style(Style::default().fg(Color::Red))
                .block(Block::default().borders(Borders::ALL).title("Error"));
            f.render_widget(error, chunks[8]);
        }
    }
}
