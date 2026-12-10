use crate::jobs::Job;
use crate::render::{self, accent, dim};
use crate::{Action, Screen, Ui, border};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};

pub const ITEMS: [(&str, &str); 6] = [
    ("Resume", "Esc"),
    ("Docsets", "Alt+2"),
    ("Settings", "Alt+3"),
    ("Run the setup again", ""),
    ("Keys", "?"),
    ("Quit", "^C"),
];

impl Ui {
    pub fn setup(&mut self) {
        let lib = &mut self.library;
        lib.welcome = true;
        if let Some(c) = &lib.catalog {
            lib.suggested = dq_app::suggest(&lib.dir, c);
        } else {
            self.jobs.push(Job::Catalog { refresh: false });
        }
        self.screen = Screen::Docsets;
    }

    pub(crate) fn menu_pick(&mut self, n: usize) -> bool {
        self.menu = None;
        match n {
            1 => self.switch(Screen::Docsets),
            2 => self.switch(Screen::Settings),
            3 => self.setup(),
            4 => self.help = true,
            5 => return true,
            _ => {}
        }
        false
    }

    pub(crate) fn menu_key(&mut self, key: KeyEvent) -> bool {
        let at = self.menu.unwrap_or(0);
        match key.code {
            KeyCode::Esc => self.menu = None,
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => self.menu = Some((at + 1) % ITEMS.len()),
            KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => {
                self.menu = Some((at + ITEMS.len() - 1) % ITEMS.len())
            }
            KeyCode::Enter | KeyCode::Char(' ') => return self.menu_pick(at),
            KeyCode::Char('q') => return true,
            _ => {}
        }
        false
    }

    pub(crate) fn draw_menu(&self, f: &mut Frame) {
        let Some(at) = self.menu else { return };
        let area = f.area();
        let w = 40u16.min(area.width);
        let h = (ITEMS.len() as u16 * 2 + 6).min(area.height);
        let rect = Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h);
        f.render_widget(Clear, rect);
        let block = border(true);
        let inner = block.inner(rect);
        f.render_widget(block, rect);
        let head = Line::from(vec![
            Span::styled("dq", accent().add_modifier(Modifier::BOLD)),
            Span::styled(concat!("  ", env!("CARGO_PKG_VERSION")), dim()),
        ])
        .centered();
        f.render_widget(Paragraph::new(head), Rect::new(inner.x, inner.y + 1, inner.width, 1));
        for (n, (label, key)) in ITEMS.iter().enumerate() {
            let y = inner.y + 3 + n as u16 * 2;
            if y >= inner.bottom() {
                break;
            }
            let row = Rect::new(inner.x + 4, y, inner.width.saturating_sub(8), 1);
            let on = n == at;
            let pad = (row.width as usize).saturating_sub(label.chars().count() + key.chars().count() + 2);
            let (text_style, key_style) =
                if on { (render::selected(), render::selected()) } else { (Default::default(), dim()) };
            let line = Line::from(vec![
                Span::styled(format!(" {label}{}", " ".repeat(pad)), text_style),
                Span::styled(format!("{key} "), key_style),
            ]);
            f.render_widget(Paragraph::new(line), row);
            self.region(Rect::new(inner.x, y, inner.width, 1), Action::Menu(n));
        }
    }
}
