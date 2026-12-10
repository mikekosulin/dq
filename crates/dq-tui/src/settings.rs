use crate::render::{self, ACCENTS, accent, dim};
use crate::{Action, Ui, border};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arrangement {
    #[default]
    Side,
    Stacked,
    Page,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub layout: Arrangement,
    pub split: u16,
    pub outline: bool,
    pub details: bool,
    pub mouse: bool,
    pub accent: usize,
    pub vim: bool,
    #[serde(skip)]
    pub path: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            layout: Arrangement::Side,
            split: 35,
            outline: true,
            details: false,
            mouse: true,
            accent: 0,
            vim: false,
            path: None,
        }
    }
}

pub const SPLIT_MIN: u16 = 20;
pub const SPLIT_MAX: u16 = 70;
const SPLIT_STEP: u16 = 5;
const LAYOUTS: [&str; 3] = ["side by side", "stacked", "page only"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Layout,
    Split,
    Outline,
    Details,
    Accent,
    Mouse,
    Vim,
    Semantic,
}

pub const FIELDS: [Field; 8] = [
    Field::Layout,
    Field::Split,
    Field::Outline,
    Field::Details,
    Field::Accent,
    Field::Mouse,
    Field::Vim,
    Field::Semantic,
];

impl Field {
    fn label(self) -> &'static str {
        match self {
            Field::Layout => "Layout",
            Field::Split => "Results width",
            Field::Outline => "Outline panel",
            Field::Details => "Text preview in results",
            Field::Accent => "Accent color",
            Field::Mouse => "Mouse",
            Field::Vim => "Vim keys",
            Field::Semantic => "Semantic search",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Field::Layout => {
                "Where the results and the page go. Side by side suits wide terminals, stacked suits tall ones, page only shows one panel at a time. In the reader, v switches the layout."
            }
            Field::Split => {
                "The share of the screen for the results. In the reader, + and - change it. You can also drag the border between the panels."
            }
            Field::Outline => {
                "A list of the headings of the page, next to the page. Click a heading to go there. It shows when the terminal is wide enough. In the reader, o turns it on or off."
            }
            Field::Details => "Shows one line of text under each result.",
            Field::Accent => {
                "The color of focus, hotkeys and headings. A \"term\" color is a slot of your terminal palette, so your theme decides the shade. The other colors look the same in every terminal."
            }
            Field::Mouse => {
                "Click and scroll everywhere. When the mouse is off, the terminal can select text again. With the mouse on, most terminals select text with Shift+drag (Option+drag in iTerm2)."
            }
            Field::Vim => {
                "Esc leaves the search box: j/k move, l or Enter opens, g/G go to the first or last result, 1/2/3 switch tabs, i or / type again, c clears the query, q quits."
            }
            Field::Semantic => {
                "Also finds text by meaning, not only by words. Downloads a 125 MB model once and builds vectors for your docsets."
            }
        }
    }

    fn toggle(self) -> bool {
        !matches!(self, Field::Layout | Field::Split | Field::Accent)
    }
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        let path = dir.join("tui.json");
        let mut s: Settings =
            std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        s.split = s.split.clamp(SPLIT_MIN, SPLIT_MAX);
        render::set_accent(s.accent);
        s.path = Some(path);
        s
    }

    pub fn save(&self) {
        if let Some(p) = &self.path
            && let Ok(json) = serde_json::to_vec_pretty(self)
        {
            let _ = std::fs::write(p, json);
        }
    }

    pub fn resize(&mut self, grow: bool) {
        self.split = if grow { self.split + SPLIT_STEP } else { self.split.saturating_sub(SPLIT_STEP) }
            .clamp(SPLIT_MIN, SPLIT_MAX);
        self.save();
    }

    pub fn cycle_layout(&mut self) {
        self.layout = match self.layout {
            Arrangement::Side => Arrangement::Stacked,
            Arrangement::Stacked => Arrangement::Page,
            Arrangement::Page => Arrangement::Side,
        };
        self.save();
    }
}

impl Ui {
    pub fn set(&mut self, field: Field, value: usize) {
        let s = &mut self.settings;
        match field {
            Field::Layout => {
                s.layout = [Arrangement::Side, Arrangement::Stacked, Arrangement::Page][value % 3]
            }
            Field::Split => s.split = (value as u16).clamp(SPLIT_MIN, SPLIT_MAX),
            Field::Outline => s.outline = value == 1,
            Field::Details => s.details = value == 1,
            Field::Mouse => s.mouse = value == 1,
            Field::Vim => {
                s.vim = value == 1;
                self.normal = false;
            }
            Field::Accent => {
                s.accent = value % ACCENTS.len();
                render::set_accent(s.accent);
            }
            Field::Semantic => {
                if (value == 1) != self.semantic {
                    self.jobs.push(crate::jobs::Job::Semantic(value == 1));
                }
                return;
            }
        }
        self.settings.save();
    }

    fn value(&self, field: Field) -> usize {
        let s = &self.settings;
        match field {
            Field::Layout => s.layout as usize,
            Field::Split => s.split as usize,
            Field::Outline => s.outline as usize,
            Field::Details => s.details as usize,
            Field::Mouse => s.mouse as usize,
            Field::Vim => s.vim as usize,
            Field::Accent => s.accent,
            Field::Semantic => self.semantic as usize,
        }
    }

    fn step(&self, field: Field, forward: bool) -> usize {
        let v = self.value(field);
        match field {
            Field::Layout => (v + if forward { 1 } else { 2 }) % 3,
            Field::Split if forward => v + SPLIT_STEP as usize,
            Field::Split => v.saturating_sub(SPLIT_STEP as usize),
            Field::Accent => (v + if forward { 1 } else { ACCENTS.len() - 1 }) % ACCENTS.len(),
            _ => 1 - v.min(1),
        }
    }

    pub(crate) fn settings_key(&mut self, key: KeyEvent) {
        let field = FIELDS[self.setting.min(FIELDS.len() - 1)];
        match key.code {
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                self.setting = (self.setting + 1).min(FIELDS.len() - 1)
            }
            KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => {
                self.setting = self.setting.saturating_sub(1)
            }
            KeyCode::Home | KeyCode::Char('g') => self.setting = 0,
            KeyCode::End | KeyCode::Char('G') => self.setting = FIELDS.len() - 1,
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('+') => {
                self.set(field, self.step(field, true))
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('-') => {
                self.set(field, self.step(field, false))
            }
            KeyCode::Char(' ') | KeyCode::Enter => self.set(field, self.step(field, true)),
            KeyCode::Esc | KeyCode::Char('q') => self.switch(crate::Screen::Search),
            KeyCode::Char('?') => self.help = true,
            _ => {}
        }
    }

    fn value_spans(&self, field: Field, selected: bool) -> Vec<(String, Style, Option<usize>)> {
        let v = self.value(field);
        if field.toggle() {
            let (mark, style) =
                if v == 1 { ("[x] on", accent().add_modifier(Modifier::BOLD)) } else { ("[ ] off", dim()) };
            return vec![(mark.to_string(), style, Some(self.step(field, true)))];
        }
        let text = match field {
            Field::Layout => LAYOUTS[v % 3].to_string(),
            Field::Split => format!("{v}%"),
            Field::Accent => ACCENTS[v % ACCENTS.len()].0.to_string(),
            _ => String::new(),
        };
        let strong = if selected { Style::new().add_modifier(Modifier::BOLD) } else { Style::new() };
        let mut out = vec![
            ("‹ ".to_string(), accent(), Some(self.step(field, false))),
            (format!("{text:^12}"), strong, Some(self.step(field, true))),
            (" ›".to_string(), accent(), Some(self.step(field, true))),
        ];
        if field == Field::Accent {
            out.push(("  ■■".to_string(), accent(), None));
        }
        out
    }

    pub(crate) fn draw_settings(&self, f: &mut Frame, area: Rect) {
        let [body, help] = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(area);
        let block = border(true).title(self.tabs(body, true)).title_top(self.status(true, None));
        let inner = block.inner(body);
        f.render_widget(block, body);
        let [list, about] =
            Layout::vertical([Constraint::Length(FIELDS.len() as u16 + 2), Constraint::Min(0)]).areas(inner);
        let label_w = 28u16;
        for (n, field) in FIELDS.iter().enumerate() {
            let y = list.y + 1 + n as u16;
            if y >= list.bottom() {
                break;
            }
            let selected = n == self.setting;
            let row = Rect::new(list.x + 1, y, list.width.saturating_sub(2), 1);
            let marker = if selected { "▌" } else { " " };
            let label_style = if selected { accent().add_modifier(Modifier::BOLD) } else { Style::new() };
            let label = Line::from(vec![
                Span::styled(marker, accent()),
                Span::styled(format!(" {}", field.label()), label_style),
            ]);
            f.render_widget(Paragraph::new(label), Rect::new(row.x, y, label_w, 1));
            let toggle = field.toggle().then(|| self.step(*field, true));
            self.region(row, Action::Setting(n, toggle));
            let mut x = row.x + label_w;
            for (text, style, value) in self.value_spans(*field, selected) {
                let w = text.chars().count() as u16;
                if x + w > row.right() {
                    break;
                }
                f.render_widget(Paragraph::new(Span::styled(text, style)), Rect::new(x, y, w, 1));
                if let Some(v) = value {
                    self.region(Rect::new(x, y, w, 1), Action::Setting(n, Some(v)));
                }
                x += w;
            }
        }
        let field = FIELDS[self.setting.min(FIELDS.len() - 1)];
        let text = vec![
            Line::styled(format!(" {}", field.label()), accent().add_modifier(Modifier::BOLD)),
            Line::styled(format!(" {}", field.about()), dim()),
        ];
        let about = Rect::new(about.x + 1, about.y, about.width.saturating_sub(4).min(90), about.height);
        f.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), about);
        self.footer(
            f,
            help,
            &[
                ("↑↓", "choose", None),
                ("←→", "change", None),
                ("Space", "toggle", Some(KeyCode::Char(' '))),
                ("^O", "next tab", None),
                ("Esc", "back", Some(KeyCode::Esc)),
            ],
        );
    }
}
