use crate::jobs::{Activity, Job};
use crate::library::State;
use crate::render::{self, accent, dim};
use crate::{Action, Screen, Seg, Ui, border, segs};
use dq_core::DocsetId;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

fn mb(bytes: u64) -> String {
    let m = bytes as f64 / 1_000_000.0;
    if m < 10.0 { format!("{m:.1} MB") } else { format!("{m:.0} MB") }
}

fn gauge(ratio: f64, width: usize) -> String {
    let filled = ((ratio.clamp(0.0, 1.0) * width as f64).round() as usize).min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

const BUTTONS: u16 = 26;

impl Ui {
    pub(crate) fn install(&mut self, slug: &str) {
        let label =
            self.library.item(slug).map(|i| i.to_docset().title()).unwrap_or_else(|| slug.to_string());
        match self.library.state(slug) {
            State::Installed => {
                self.notice = Some(format!("{label} is installed. Press d to remove it."));
            }
            _ if self.jobs.activity(slug).is_some() => {}
            _ => {
                self.jobs.push(Job::Install(slug.to_string()));
                self.notice = Some(format!("{label}: download started. You can keep working."));
            }
        }
    }

    pub(crate) fn install_suggested(&mut self) {
        for slug in self.library.missing_suggestions() {
            self.install(&slug);
        }
    }

    fn ask_remove(&mut self) {
        if let Some(item) = self.library.current()
            && self.library.state(&item.slug) != State::Available
        {
            self.library.confirm = Some(item.slug.clone());
        }
    }

    pub(crate) fn confirm_remove(&mut self, yes: bool) {
        if let Some(slug) = self.library.confirm.take()
            && yes
        {
            self.jobs.push(Job::Remove(DocsetId::new(&slug)));
        }
    }

    pub(crate) fn docsets_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if self.library.confirm.is_some() {
            self.confirm_remove(matches!(key.code, KeyCode::Char('y') | KeyCode::Enter));
            return;
        }
        let rows = self.library.rows().len();
        let last = rows.saturating_sub(1);
        let lib = &mut self.library;
        if lib.filtering {
            match key.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Down | KeyCode::Tab => lib.filtering = false,
                _ => {
                    if lib.input.key(key) == Some(true) {
                        lib.selected = 0;
                    }
                }
            }
            return;
        }
        match key.code {
            KeyCode::Esc if !lib.input.is_empty() => {
                lib.input.clear();
                lib.selected = 0;
            }
            KeyCode::Esc | KeyCode::Char('q') => self.switch(Screen::Search),
            KeyCode::Char('/') => lib.filtering = true,
            KeyCode::Down | KeyCode::Char('j') => lib.selected = (lib.selected + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => lib.selected = lib.selected.saturating_sub(1),
            KeyCode::PageDown => lib.selected = (lib.selected + 10).min(last),
            KeyCode::PageUp => lib.selected = lib.selected.saturating_sub(10),
            KeyCode::Char('d') if ctrl => lib.selected = (lib.selected + 10).min(last),
            KeyCode::Char('u') if ctrl => lib.selected = lib.selected.saturating_sub(10),
            KeyCode::Home | KeyCode::Char('g') => lib.selected = 0,
            KeyCode::End | KeyCode::Char('G') => lib.selected = last,
            KeyCode::Enter | KeyCode::Char('i') | KeyCode::Char(' ') => {
                if let Some(slug) = lib.current().map(|i| i.slug.clone()) {
                    self.install(&slug);
                }
            }
            KeyCode::Char('d') | KeyCode::Delete | KeyCode::Backspace => self.ask_remove(),
            KeyCode::Char('a') => self.install_suggested(),
            KeyCode::Char('u') => {
                self.jobs.push(Job::Catalog { refresh: true });
                self.jobs.push(Job::Update);
            }
            KeyCode::Char('s') => self.jobs.push(Job::Semantic(!self.semantic)),
            KeyCode::Char('?') => self.help = true,
            _ => {}
        }
    }

    fn row_right(
        &self,
        n: usize,
        slug: &str,
        size: u64,
        selected: bool,
    ) -> Vec<(String, Style, Option<Action>)> {
        let lib = &self.library;
        if lib.confirm.as_deref() == Some(slug) {
            return vec![
                ("remove? ".into(), render::warn(), None),
                ("[ yes ]".into(), render::warn().add_modifier(Modifier::BOLD), Some(Action::Confirm(true))),
                (" ".into(), Style::new(), None),
                ("[ no ]".into(), Style::new(), Some(Action::Confirm(false))),
            ];
        }
        let button = |text: &str, style: Style, action: Action| (format!("[ {text} ]"), style, Some(action));
        match self.jobs.activity(slug) {
            Some(Activity::Downloading(ratio, done)) => {
                let text = match ratio {
                    Some(r) => format!("{} {:>3}%", gauge(r, 12), (r * 100.0) as u32),
                    None => format!("downloading {}", mb(done)),
                };
                vec![(text, accent(), None)]
            }
            Some(Activity::Queued) => vec![("queued…".into(), dim(), None)],
            Some(Activity::Indexing) => vec![("indexing…".into(), accent(), None)],
            Some(Activity::Removing) => vec![("removing…".into(), render::warn(), None)],
            None => {
                let strong = if selected { Modifier::BOLD | Modifier::REVERSED } else { Modifier::BOLD };
                match lib.state(slug) {
                    State::Available => vec![
                        (format!("{:>8}  ", mb(size)), dim(), None),
                        button("Install", accent().add_modifier(strong), Action::Install(n)),
                    ],
                    State::Stale => vec![
                        ("update ready  ".into(), render::warn(), None),
                        button("Update", render::warn().add_modifier(strong), Action::Install(n)),
                    ],
                    State::Installed => vec![
                        ("✓ installed  ".into(), accent(), None),
                        button("remove", dim(), Action::Remove(n)),
                    ],
                }
            }
        }
    }

    pub(crate) fn draw_docsets(&self, f: &mut Frame, area: Rect) {
        let lib = &self.library;
        let intro = if lib.welcome { 6 } else { 0 };
        let busy = if self.jobs.is_idle() { 0 } else { 4 };
        let [top, search, body, downloads, help] = Layout::vertical([
            Constraint::Length(intro),
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(busy),
            Constraint::Length(1),
        ])
        .areas(area);

        if lib.welcome {
            self.draw_welcome(f, top);
        }

        let block = if lib.welcome {
            let (t, _) = segs(vec![Seg::new("filter")], lib.filtering);
            border(lib.filtering).title(t)
        } else {
            border(lib.filtering)
                .title(self.tabs(search, lib.filtering))
                .title_top(self.status(lib.filtering, None))
        };
        let placeholder =
            if lib.filtering { "type to filter the catalog" } else { "press / to filter the catalog" };
        self.draw_input(f, search, &lib.input, placeholder, block, lib.filtering);
        if !lib.filtering {
            self.region(search.inner(Margin { vertical: 1, horizontal: 1 }), Action::Key(KeyCode::Char('/')));
        }

        let rows = lib.rows();
        let parts = match &lib.catalog {
            None => vec![Seg::new("loading the DevDocs catalog…")],
            Some(_) => vec![
                Seg::new("catalog"),
                Seg::new(format!("{} shown", rows.len())).style(dim()),
                Seg::new(format!("{} installed", lib.installed.len())).style(dim()),
            ],
        };
        let focused = !lib.filtering;
        let (title, _) = segs(parts, focused);
        let block = border(focused).title(title);
        let inner = block.inner(body);
        f.render_widget(block, body);
        let height = inner.height as usize;
        let offset = lib.selected.saturating_sub(height.saturating_sub(1));
        for (n, item) in rows.iter().enumerate().skip(offset).take(height) {
            let y = inner.y + (n - offset) as u16;
            let selected = n == lib.selected;
            let row = Rect::new(inner.x, y, inner.width, 1);
            if selected {
                f.render_widget(Paragraph::new("▌").style(accent()), Rect::new(row.x, y, 1, 1));
            }
            let mut left = vec![
                Span::raw(" "),
                Span::styled(
                    item.to_docset().title(),
                    if selected { Style::new().add_modifier(Modifier::BOLD) } else { Style::new() },
                ),
                Span::styled(format!("  {}", item.slug), dim()),
            ];
            if lib.suggested.contains(&item.slug) {
                left.push(Span::styled("  ★ for this folder", accent()));
            }
            let lw = row.width.saturating_sub(BUTTONS + 1);
            f.render_widget(Paragraph::new(Line::from(left)), Rect::new(row.x + 1, y, lw, 1));
            self.region(row, Action::Docset(n));
            let parts = self.row_right(n, &item.slug, item.db_size, selected);
            let total: u16 = parts.iter().map(|(t, ..)| t.chars().count() as u16).sum();
            let mut x = row.right().saturating_sub(total + 1);
            for (text, style, action) in parts {
                let w = text.chars().count() as u16;
                f.render_widget(Paragraph::new(Span::styled(text, style)), Rect::new(x, y, w, 1));
                if let Some(a) = action {
                    self.region(Rect::new(x, y, w, 1), a);
                }
                x += w;
            }
        }

        if busy > 0 {
            self.draw_downloads(f, downloads);
        }

        let keys: &[(&str, &str, Option<KeyCode>)] = if lib.confirm.is_some() {
            &[("y", "remove", Some(KeyCode::Char('y'))), ("n / Esc", "keep", Some(KeyCode::Esc))]
        } else if lib.filtering {
            &[
                ("type", "filter", None),
                ("Enter/↓", "to the list", Some(KeyCode::Enter)),
                ("Esc", "done", Some(KeyCode::Esc)),
            ]
        } else {
            &[
                ("↑↓", "choose", None),
                ("Enter", "install", Some(KeyCode::Enter)),
                ("d", "remove", Some(KeyCode::Char('d'))),
                ("u", "update all", Some(KeyCode::Char('u'))),
                ("/", "filter", Some(KeyCode::Char('/'))),
                ("s", "semantic", Some(KeyCode::Char('s'))),
                ("Esc", "back", Some(KeyCode::Esc)),
            ]
        };
        if lib.confirm.is_some() || lib.filtering {
            self.hint_bar(f, help, keys);
        } else {
            self.footer(f, help, keys);
        }
    }

    fn draw_welcome(&self, f: &mut Frame, area: Rect) {
        let lib = &self.library;
        let block =
            border(true).title(self.tabs(area, true)).title_top(self.status(true, Some("welcome".into())));
        let inner = block.inner(area);
        f.render_widget(block, area);
        let rows = Layout::vertical([Constraint::Length(1); 4]).split(inner);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" Welcome to dq. ", Style::new().add_modifier(Modifier::BOLD)),
                Span::raw("Install the docs you use. They download once and then work offline."),
            ]))
            .wrap(Wrap { trim: true }),
            rows[0],
        );
        let missing = lib.missing_suggestions();
        if missing.is_empty() {
            let text = if lib.suggested.is_empty() {
                " Pick docs below: Enter installs the selected one. Esc goes to the search."
            } else {
                " The docs for this folder are installed. Esc goes to the search."
            };
            f.render_widget(Paragraph::new(Span::styled(text, dim())), rows[1]);
        } else {
            let size: u64 = missing.iter().filter_map(|s| lib.item(s)).map(|i| i.db_size).sum();
            let label =
                format!("[ Install the docs for this folder: {} ({}) ]", missing.join(", "), mb(size));
            let w = (label.chars().count() as u16).min(rows[1].width.saturating_sub(1));
            let r = Rect::new(rows[1].x + 1, rows[1].y, w, 1);
            f.render_widget(Paragraph::new(Span::styled(label, render::selected())), r);
            self.region(r, Action::Key(KeyCode::Char('a')));
            let after = Rect::new(r.right() + 1, r.y, rows[1].right().saturating_sub(r.right() + 1), 1);
            f.render_widget(Paragraph::new(Span::styled(" or press a", dim())), after);
        }
        let check = if self.semantic { "[x]" } else { "[ ]" };
        let line = Line::from(vec![
            Span::styled(format!(" {check} "), if self.semantic { accent() } else { dim() }),
            Span::raw("Semantic search: also find text by meaning (+125 MB model). Press "),
            Span::styled("s", render::hotkey()),
            Span::raw(" or click."),
        ]);
        f.render_widget(Paragraph::new(line), rows[2]);
        self.region(rows[2], Action::Key(KeyCode::Char('s')));
    }

    fn draw_downloads(&self, f: &mut Frame, area: Rect) {
        let waiting = self.jobs.waiting();
        let mut parts = vec![Seg::new("downloads").style(accent().add_modifier(Modifier::BOLD))];
        if waiting > 0 {
            parts.push(Seg::new(format!("{waiting} more queued")).style(dim()));
        }
        let (title, _) = segs(parts, true);
        let block = border(true).title(title);
        let inner = block.inner(area);
        f.render_widget(block, area);
        let status = self.jobs.status().unwrap_or_else(|| "starting…".into());
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!(" {} ", crate::spinner()), accent()),
                Span::raw(status),
            ])),
            Rect::new(inner.x, inner.y, inner.width, 1),
        );
        if let Some(r) = self.jobs.ratio()
            && inner.height > 1
        {
            let w = inner.width.saturating_sub(10) as usize;
            let line = Line::from(vec![
                Span::raw(" "),
                Span::styled(gauge(r, w), accent()),
                Span::styled(
                    format!(" {:>3}%", (r * 100.0) as u32),
                    Style::new().add_modifier(Modifier::BOLD),
                ),
            ]);
            f.render_widget(Paragraph::new(line), Rect::new(inner.x, inner.y + 1, inner.width, 1));
        }
    }
}
