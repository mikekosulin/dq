mod clipboard;
mod docsets;
mod menu;
mod reader;
pub use reader::{Visit, resolve};
mod settings;
pub use settings::{Arrangement, Settings};
pub mod input;
pub mod jobs;
pub mod library;
pub mod render;

use dq_app::{App, Remote};
use dq_core::{Entry, Page, plain_inline as inline};
use dq_search::Hit;
use input::Input;
use jobs::{Done, Job, Jobs};
use library::Library;
use ratatui::Frame;
use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::{Constraint, Layout, Margin, Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Clear, List, ListItem, ListState, Padding, Paragraph, Scrollbar, ScrollbarOrientation,
    ScrollbarState, Wrap,
};
use render::{Doc, accent, dim};
use std::cell::RefCell;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub type Handler = Arc<dyn Fn(&str) -> anyhow::Result<()> + Send + Sync>;

const RESULTS: usize = 30;
const SYMBOLS: usize = 12;
const SECTIONS_PER_PAGE: usize = 2;
const WHEEL: i64 = 3;

#[derive(Debug, Clone)]
pub enum Item {
    Symbol(Entry),
    Section(Hit),
    Recent(Visit),
    Saved(Visit),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Results,
    Page,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Search,
    Docsets,
    Settings,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Tab(Screen),
    Key(KeyCode),
    Result(usize),
    Page,
    Jump(i64),
    Scrollbar(Rect),
    Divider,
    Docset(usize),
    Install(usize),
    Remove(usize),
    Confirm(bool),
    Setting(usize, Option<usize>),
    Dismiss,
    Copy(usize),
    Link(usize),
    Bookmark,
    Scope(Option<usize>),
    Search,
    Menu(usize),
}

struct Rendered {
    key: String,
    raw: bool,
    width: usize,
    doc: Doc,
    tops: Vec<usize>,
}

#[derive(Default, Clone)]
struct Geometry {
    base: i64,
    max_top: i64,
    height: i64,
    headings: Vec<(String, i64)>,
    results: Rect,
    body: Rect,
    outline: Rect,
    regions: Vec<(Rect, Action)>,
}

pub struct Ui {
    pub input: Input,
    pub items: Vec<Item>,
    pub selected: usize,
    pub page: Option<Page>,
    pub anchor: String,
    pub anchor_offset: Option<usize>,
    pub scroll: i32,
    pub raw: bool,
    pub focus: Focus,
    pub screen: Screen,
    pub help: bool,
    pub notice: Option<String>,
    pub semantic: bool,
    pub library: Library,
    pub jobs: Jobs,
    pub settings: Settings,
    pub setting: usize,
    pub history: reader::History,
    pub find: reader::Find,
    pub link: Option<usize>,
    pub normal: bool,
    pub menu: Option<usize>,
    pending_g: bool,
    pub scope: Vec<dq_core::DocsetId>,
    pub clipboard: Handler,
    pub opener: Handler,
    copied: Option<(String, usize, std::time::Instant)>,
    drag: Option<Action>,
    cache: RefCell<Option<Rendered>>,
    geo: RefCell<Geometry>,
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        Self::with_remote(Remote::devdocs())
    }

    pub fn with_remote(remote: Remote) -> Self {
        Self {
            input: Input::default(),
            items: vec![],
            selected: 0,
            page: None,
            anchor: String::new(),
            anchor_offset: None,
            scroll: 0,
            raw: false,
            focus: Focus::Results,
            screen: Screen::Search,
            help: false,
            notice: None,
            semantic: false,
            library: Library::default(),
            jobs: Jobs::new(remote),
            settings: Settings::default(),
            setting: 0,
            history: reader::History::default(),
            find: reader::Find::default(),
            link: None,
            normal: false,
            menu: None,
            pending_g: false,
            scope: vec![],
            clipboard: Arc::new(clipboard::copy),
            opener: Arc::new(clipboard::open),
            copied: None,
            drag: None,
            cache: RefCell::new(None),
            geo: RefCell::new(Geometry::default()),
        }
    }

    pub fn query(&self) -> &str {
        self.input.as_str()
    }

    pub fn start(&mut self, app: &App, dir: &Path) -> anyhow::Result<()> {
        self.jobs.attach(app);
        self.settings = Settings::load(app.data_dir());
        self.history = reader::History::load(app.data_dir());
        self.items = self.recent_items();
        self.semantic = app.semantic_model()?.is_some();
        self.notice = outdated_notice(app)?;
        self.library.installed = app.installed()?;
        self.library.dir = dir.to_path_buf();
        if self.library.installed.is_empty() {
            self.library.welcome = true;
            self.open_docsets();
        }
        Ok(())
    }

    pub fn switch(&mut self, screen: Screen) {
        match screen {
            Screen::Docsets => self.open_docsets(),
            other => {
                self.library.welcome = false;
                self.screen = other;
            }
        }
    }

    fn region(&self, rect: Rect, action: Action) {
        self.geo.borrow_mut().regions.push((rect, action));
    }

    fn open_docsets(&mut self) {
        self.screen = Screen::Docsets;
        if self.library.catalog.is_none() {
            self.jobs.push(Job::Catalog { refresh: false });
        }
    }

    pub async fn paste(&mut self, app: &App, text: &str) -> anyhow::Result<()> {
        match self.screen {
            Screen::Search => {
                self.input.insert(text);
                self.focus = Focus::Results;
                self.refresh(app).await
            }
            Screen::Docsets => {
                self.library.input.insert(text);
                self.library.filtering = true;
                self.library.selected = 0;
                Ok(())
            }
            Screen::Settings => Ok(()),
        }
    }

    pub async fn key(&mut self, app: &App, key: KeyEvent) -> anyhow::Result<bool> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == KeyCode::Char('c') {
            return Ok(true);
        }
        if self.help {
            self.help = false;
            return Ok(false);
        }
        if self.menu.is_some() {
            return Ok(self.menu_key(key));
        }
        let empty_query =
            self.screen == Screen::Search && self.focus == Focus::Results && self.input.is_empty();
        if key.code == KeyCode::F(1) || (empty_query && key.code == KeyCode::Char('?')) {
            self.help = true;
            return Ok(false);
        }
        if ctrl && key.code == KeyCode::Char('o') {
            self.switch(match self.screen {
                Screen::Search => Screen::Docsets,
                Screen::Docsets => Screen::Settings,
                Screen::Settings => Screen::Search,
            });
            return Ok(false);
        }
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let typing = match self.screen {
            Screen::Search => self.focus == Focus::Results && !self.normal,
            Screen::Docsets => self.library.filtering,
            Screen::Settings => false,
        };
        if let KeyCode::Char(c @ ('1' | '2' | '3')) = key.code
            && (alt || !typing)
        {
            self.switch(match c {
                '1' => Screen::Search,
                '2' => Screen::Docsets,
                _ => Screen::Settings,
            });
            return Ok(false);
        }
        match self.screen {
            Screen::Search if self.focus == Focus::Page => self.reader_key(app, key).await,
            Screen::Search => self.search_key(app, key).await,
            Screen::Docsets => {
                self.docsets_key(key);
                Ok(false)
            }
            Screen::Settings => {
                self.settings_key(key);
                Ok(false)
            }
        }
    }

    fn half(&self) -> i64 {
        (self.geo.borrow().height / 2).max(1)
    }

    fn full(&self) -> i64 {
        (self.geo.borrow().height - 2).max(1)
    }

    fn top(&self) -> i64 {
        let g = self.geo.borrow();
        let top = g.base + self.scroll as i64;
        if g.height > 0 { top.clamp(0, g.max_top) } else { top }
    }

    fn scroll_to(&mut self, top: i64) {
        let g = self.geo.borrow();
        let top = if g.height > 0 { top.clamp(0, g.max_top) } else { top };
        self.scroll = (top - g.base) as i32;
        drop(g);
        self.save_position();
    }

    fn scroll_by(&mut self, delta: i64) {
        self.scroll_to(self.top() + delta);
    }

    fn heading_jump(&mut self, forward: bool) {
        let top = self.top();
        let tops: Vec<i64> = self.geo.borrow().headings.iter().map(|(_, t)| *t).collect();
        let next = if forward {
            tops.into_iter().find(|t| *t > top)
        } else {
            tops.into_iter().rev().find(|t| *t < top)
        };
        if let Some(t) = next {
            self.scroll_to(t);
        }
    }

    fn page_scroll_key(&mut self, key: &KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        match key.code {
            KeyCode::PageDown => self.scroll_by(self.full()),
            KeyCode::PageUp => self.scroll_by(-self.full()),
            KeyCode::Char('d') if ctrl => self.scroll_by(self.half()),
            KeyCode::Char('u') if ctrl => self.scroll_by(-self.half()),
            KeyCode::Char('f') if ctrl => self.scroll_by(self.full()),
            KeyCode::Char('b') if ctrl => self.scroll_by(-self.full()),
            KeyCode::Down if shift => self.scroll_by(1),
            KeyCode::Up if shift => self.scroll_by(-1),
            KeyCode::Char('r') if ctrl => self.raw = !self.raw,
            _ => return false,
        }
        true
    }

    async fn normal_key(&mut self, app: &App, key: KeyEvent) -> anyhow::Result<bool> {
        let g = std::mem::take(&mut self.pending_g);
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.select(app, self.selected.saturating_add(1)).await?,
            KeyCode::Char('k') | KeyCode::Up => self.select(app, self.selected.saturating_sub(1)).await?,
            KeyCode::Char('g') if g => self.select(app, 0).await?,
            KeyCode::Char('g') => self.pending_g = true,
            KeyCode::Home => self.select(app, 0).await?,
            KeyCode::Char('G') | KeyCode::End => self.select(app, usize::MAX).await?,
            KeyCode::Char('l') | KeyCode::Enter | KeyCode::Tab if !self.items.is_empty() => {
                if self.page.is_none() {
                    self.select(app, self.selected).await?;
                }
                self.read();
            }
            KeyCode::Char('i') | KeyCode::Char('a') | KeyCode::Char('/') => self.normal = false,
            KeyCode::Char('c') => {
                self.input.clear();
                self.normal = false;
                self.refresh(app).await?;
            }
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Char('?') => self.help = true,
            KeyCode::Esc => self.menu = Some(0),
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.normal = false;
                self.input.insert(ch.encode_utf8(&mut [0; 4]));
                self.refresh(app).await?;
            }
            _ => {}
        }
        Ok(false)
    }

    async fn search_key(&mut self, app: &App, key: KeyEvent) -> anyhow::Result<bool> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if self.page_scroll_key(&key) {
            return Ok(false);
        }
        if self.normal {
            return self.normal_key(app, key).await;
        }
        match key.code {
            KeyCode::Esc => self.normal = true,
            KeyCode::Enter | KeyCode::Tab if !self.items.is_empty() => {
                if self.page.is_none() {
                    self.select(app, self.selected).await?;
                }
                self.read();
            }
            KeyCode::Down => self.select(app, self.selected.saturating_add(1)).await?,
            KeyCode::Up => self.select(app, self.selected.saturating_sub(1)).await?,
            KeyCode::Char('s') if ctrl => {
                self.cycle_scope();
                self.refresh(app).await?;
            }
            KeyCode::Char('n') if ctrl => self.select(app, self.selected.saturating_add(1)).await?,
            KeyCode::Char('p') if ctrl => self.select(app, self.selected.saturating_sub(1)).await?,
            _ => {
                if self.input.key(key) == Some(true) {
                    self.refresh(app).await?;
                }
            }
        }
        Ok(false)
    }

    async fn reader_key(&mut self, app: &App, key: KeyEvent) -> anyhow::Result<bool> {
        if self.find.open {
            self.find_key(key);
            return Ok(false);
        }
        if self.page_scroll_key(&key) {
            return Ok(false);
        }
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let finding = !self.find.hits.is_empty();
        match key.code {
            KeyCode::Left if alt => self.go(app, true).await?,
            KeyCode::Right if alt => self.go(app, false).await?,
            KeyCode::Char('H') | KeyCode::Backspace => self.go(app, true).await?,
            KeyCode::Char('L') => self.go(app, false).await?,
            KeyCode::Char('/') => {
                self.find.open = true;
                self.find.input.clear();
                self.find.hits.clear();
            }
            KeyCode::Char('y') => self.copy_visible(),
            KeyCode::Char('m') => self.toggle_bookmark(),
            KeyCode::Char('f') | KeyCode::Char('F') if !self.visible_links().is_empty() => {
                self.cycle_link(key.code == KeyCode::Char('f'))
            }
            KeyCode::Char('f') | KeyCode::Char('F') => self.notice = Some("No links on the screen".into()),
            KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.focus = Focus::Results
            }
            KeyCode::Enter => {
                if let Some(i) = self.link {
                    self.follow(app, i).await?;
                }
            }
            KeyCode::Char('n') if finding => self.find_step(true),
            KeyCode::Char('N') if finding => self.find_step(false),
            KeyCode::Esc if finding => self.find.hits.clear(),
            KeyCode::Esc if self.link.is_some() => self.link = None,
            KeyCode::Esc => {
                self.focus = Focus::Results;
                self.normal = true;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = Focus::Results;
                self.normal = false;
            }
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Char('?') => self.help = true,
            KeyCode::Down | KeyCode::Char('j') => self.scroll_by(1),
            KeyCode::Up | KeyCode::Char('k') => self.scroll_by(-1),
            KeyCode::Char('d') => self.scroll_by(self.half()),
            KeyCode::Char('u') => self.scroll_by(-self.half()),
            KeyCode::Char(' ') => self.scroll_by(self.full()),
            KeyCode::Char('b') => self.scroll_by(-self.full()),
            KeyCode::Home | KeyCode::Char('g') => self.scroll_to(0),
            KeyCode::End | KeyCode::Char('G') => self.scroll_to(i64::MAX / 4),
            KeyCode::Char(']') => self.heading_jump(true),
            KeyCode::Char('[') => self.heading_jump(false),
            KeyCode::Char('n') => self.select(app, self.selected.saturating_add(1)).await?,
            KeyCode::Char('p') => self.select(app, self.selected.saturating_sub(1)).await?,
            KeyCode::Char('v') => self.settings.cycle_layout(),
            KeyCode::Char('+') | KeyCode::Char('=') => self.settings.resize(true),
            KeyCode::Char('-') => self.settings.resize(false),
            KeyCode::Char('o') => {
                self.settings.outline = !self.settings.outline;
                self.settings.save();
            }
            _ => {}
        }
        Ok(false)
    }

    pub async fn mouse(&mut self, app: &App, m: MouseEvent) -> anyhow::Result<bool> {
        let at = Position::new(m.column, m.row);
        let geo = self.geo.borrow().clone();
        if self.help {
            if matches!(m.kind, MouseEventKind::Down(_)) {
                self.help = false;
            }
            return Ok(false);
        }
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let hit = geo.regions.iter().rev().find(|(r, _)| r.contains(at)).map(|(_, a)| a.clone());
                if self.menu.is_some() && !matches!(hit, Some(Action::Menu(_))) {
                    self.menu = None;
                    return Ok(false);
                }
                if let Some(action) = hit {
                    return self.act(app, action, at).await;
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => match self.drag.clone() {
                Some(Action::Divider) => {
                    let b = geo.body;
                    let pct = match self.settings.layout {
                        Arrangement::Stacked => {
                            (at.y.saturating_sub(b.y) as u32 * 100 / b.height.max(1) as u32) as u16
                        }
                        _ => (at.x.saturating_sub(b.x) as u32 * 100 / b.width.max(1) as u32) as u16,
                    };
                    self.settings.split = pct.clamp(settings::SPLIT_MIN, settings::SPLIT_MAX);
                }
                Some(Action::Scrollbar(r)) => self.scrollbar_to(r, at.y),
                _ => {}
            },
            MouseEventKind::Up(_) => {
                if self.drag.take() == Some(Action::Divider) {
                    self.settings.save();
                }
            }
            MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                let down = m.kind == MouseEventKind::ScrollDown;
                match self.screen {
                    Screen::Docsets => {
                        let last = self.library.rows().len().saturating_sub(1);
                        let lib = &mut self.library;
                        lib.selected =
                            if down { (lib.selected + 1).min(last) } else { lib.selected.saturating_sub(1) };
                    }
                    Screen::Settings => {
                        self.setting = if down {
                            (self.setting + 1).min(settings::FIELDS.len() - 1)
                        } else {
                            self.setting.saturating_sub(1)
                        };
                    }
                    Screen::Search if geo.results.contains(at) => {
                        let i = if down {
                            self.selected.saturating_add(1)
                        } else {
                            self.selected.saturating_sub(1)
                        };
                        self.select(app, i).await?;
                    }
                    Screen::Search => self.scroll_by(if down { WHEEL } else { -WHEEL }),
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn scrollbar_to(&mut self, r: Rect, y: u16) {
        let max_top = self.geo.borrow().max_top;
        let rel = y.saturating_sub(r.y).min(r.height.saturating_sub(1)) as i64;
        self.scroll_to(rel * max_top / (r.height.saturating_sub(1).max(1) as i64));
    }

    pub async fn act(&mut self, app: &App, action: Action, at: Position) -> anyhow::Result<bool> {
        match action {
            Action::Tab(screen) => self.switch(screen),
            Action::Key(code) => return self.key(app, KeyEvent::new(code, KeyModifiers::NONE)).await,
            Action::Result(i) => {
                if i == self.selected && self.page.is_some() {
                    self.read();
                } else {
                    self.select(app, i).await?;
                    self.focus = Focus::Results;
                }
            }
            Action::Page => self.read(),
            Action::Jump(top) => {
                self.read();
                self.scroll_to(top);
            }
            Action::Scrollbar(r) => {
                self.scrollbar_to(r, at.y);
                self.drag = Some(Action::Scrollbar(r));
            }
            Action::Divider => self.drag = Some(Action::Divider),
            Action::Docset(i) => {
                self.library.selected = i;
                self.library.filtering = false;
            }
            Action::Install(i) | Action::Remove(i) => {
                self.library.selected = i;
                self.library.filtering = false;
                if let Some(slug) = self.library.current().map(|i| i.slug.clone()) {
                    if matches!(action, Action::Install(_)) {
                        self.install(&slug);
                    } else {
                        self.library.confirm = Some(slug);
                    }
                }
            }
            Action::Confirm(yes) => self.confirm_remove(yes),
            Action::Setting(n, value) => {
                self.setting = n;
                if let Some(v) = value {
                    self.set(settings::FIELDS[n], v);
                }
            }
            Action::Dismiss => self.notice = None,
            Action::Copy(i) => self.copy_block(i),
            Action::Bookmark => self.toggle_bookmark(),
            Action::Search => {
                self.focus = Focus::Results;
                self.find.open = false;
                self.normal = false;
            }
            Action::Menu(n) => return Ok(self.menu_pick(n)),
            Action::Scope(i) => {
                self.toggle_scope(i);
                self.refresh(app).await?;
            }
            Action::Link(i) => {
                self.read();
                self.follow(app, i).await?;
            }
        }
        Ok(false)
    }

    pub async fn apply(&mut self, app: &App, done: anyhow::Result<Done>) -> anyhow::Result<()> {
        let done = match done {
            Ok(d) => d,
            Err(e) => {
                self.notice = Some(format!("{e:#}"));
                return Ok(());
            }
        };
        match done {
            Done::Catalog(catalog) => {
                if self.library.catalog.is_none() && self.library.welcome {
                    self.library.suggested = dq_app::suggest(&self.library.dir, &catalog);
                }
                self.library.catalog = Some(catalog);
            }
            Done::Installed(r) => self.notice = Some(format!("Installed {}", r.docset.title())),
            Done::Updated(r) => {
                self.notice = Some(match (r.updated.len(), r.failed.first()) {
                    (_, Some((id, e))) => format!("Could not update {id}: {e}"),
                    (0, None) => "All docsets are up to date".into(),
                    (n, None) => format!("Updated {n} docsets"),
                })
            }
            Done::Removed(id) => self.notice = Some(format!("Removed {id}")),
            Done::Semantic(on) => {
                self.semantic = on;
                self.notice =
                    Some(if on { "Semantic search is on" } else { "Semantic search is off" }.into());
            }
        }
        self.library.installed = app.installed()?;
        if let Some(c) = &self.library.catalog {
            self.library.stale = app.stale(c)?;
        }
        if !app.outdated()?.is_empty() {
            self.notice = outdated_notice(app)?;
        }
        if !self.input.is_empty() {
            let (selected, scroll) = (self.selected, self.scroll);
            self.refresh(app).await?;
            self.select(app, selected).await?;
            self.scroll = scroll;
        }
        Ok(())
    }

    pub async fn settle(&mut self, app: &Arc<App>) -> anyhow::Result<()> {
        while let Some(done) = self.jobs.next(app).await {
            self.apply(app, done).await?;
        }
        Ok(())
    }

    async fn refresh(&mut self, app: &App) -> anyhow::Result<()> {
        self.items.clear();
        self.page = None;
        self.anchor.clear();
        self.anchor_offset = None;
        self.scroll = 0;
        self.selected = 0;
        if self.input.as_str().trim().is_empty() {
            self.items = self.recent_items();
            return Ok(());
        }
        let res = app.search(self.input.as_str(), &self.scope, RESULTS * 2).await?;
        self.items.extend(res.symbols.into_iter().take(SYMBOLS).map(Item::Symbol));
        let mut per_page: std::collections::HashMap<(String, String), usize> = Default::default();
        for h in res.chunks {
            let page = h.path.split('#').next().unwrap_or(&h.path).to_string();
            let n = per_page.entry((h.docset.to_string(), page)).or_default();
            *n += 1;
            if *n <= SECTIONS_PER_PAGE {
                self.items.push(Item::Section(h));
            }
        }
        self.select(app, 0).await
    }

    async fn select(&mut self, app: &App, index: usize) -> anyhow::Result<()> {
        if self.items.is_empty() {
            return Ok(());
        }
        self.selected = index.min(self.items.len() - 1);
        self.find.hits.clear();
        self.link = None;
        let (docset, path, anchor) = match &self.items[self.selected] {
            Item::Symbol(e) => (&e.docset, e.path.as_str(), last_segment(&e.name).to_string()),
            Item::Section(h) => (&h.docset, h.path.as_str(), h.headings.last().cloned().unwrap_or_default()),
            Item::Recent(v) | Item::Saved(v) => {
                let v = Visit { scroll: 0, ..v.clone() };
                return self.open_visit(app, &v);
            }
        };
        let own_heading = match &self.items[self.selected] {
            Item::Section(h) => h.headings.last().cloned(),
            _ => None,
        };
        self.page = app.page(docset, path)?;
        let fragment = path.split_once('#').map(|(_, f)| f);
        let offset = fragment.and_then(|f| self.page.as_ref()?.anchor(f));
        self.anchor_offset = match (offset, own_heading, self.page.as_ref()) {
            (Some(o), Some(h), Some(p)) => (heading_at(&p.markdown, o) == h).then_some(o),
            (o, _, _) => o,
        };
        self.anchor = inline(&anchor);
        self.scroll = 0;
        Ok(())
    }

    fn footer(&self, f: &mut Frame, area: Rect, keys: &[(&str, &str, Option<KeyCode>)]) {
        if let Some(s) = self.jobs.status() {
            f.render_widget(Paragraph::new(Line::styled(format!(" {} {s}", spinner()), accent())), area);
            return;
        }
        if let Some(n) = &self.notice {
            let line = Line::from(vec![
                Span::styled(format!(" ! {n} "), render::warn()),
                Span::styled(" ✕ ", dim().add_modifier(Modifier::REVERSED)),
            ]);
            f.render_widget(Paragraph::new(line), area);
            self.region(area, Action::Dismiss);
            return;
        }
        self.hint_bar(f, area, keys);
    }

    fn hint_bar(&self, f: &mut Frame, area: Rect, keys: &[(&str, &str, Option<KeyCode>)]) {
        let mut spans = vec![Span::raw(" ")];
        let mut x = area.x + 1;
        for (i, (k, d, code)) in keys.iter().enumerate() {
            if i > 0 {
                spans.push(Span::raw("  "));
                x += 2;
            }
            let w = (k.chars().count() + 1 + d.chars().count()) as u16;
            spans.push(Span::styled(k.to_string(), render::hotkey()));
            spans.push(Span::styled(format!(" {d}"), Style::new()));
            if let Some(code) = code {
                self.region(Rect::new(x, area.y, w, 1), Action::Key(*code));
            }
            x += w;
        }
        f.render_widget(Paragraph::new(Line::from(spans)), area);
    }

    pub fn draw(&self, f: &mut Frame) {
        self.geo.borrow_mut().regions.clear();
        let rest = f.area();
        match self.screen {
            Screen::Search => self.draw_search(f, rest),
            Screen::Docsets => self.draw_docsets(f, rest),
            Screen::Settings => self.draw_settings(f, rest),
        }
        self.draw_menu(f);
        if self.help {
            draw_help(f);
        }
    }

    fn draw_input(
        &self,
        f: &mut Frame,
        area: Rect,
        input: &Input,
        placeholder: &str,
        block: Block,
        cursor: bool,
    ) {
        let inner = block.inner(area);
        let prompt = Span::styled(" › ", if cursor { accent().add_modifier(Modifier::BOLD) } else { dim() });
        let used = 3u16;
        let (text, col) = input.view(inner.width.saturating_sub(used + 1) as usize);
        let body = if input.is_empty() {
            Span::styled(placeholder.to_string(), dim().add_modifier(Modifier::ITALIC))
        } else {
            Span::raw(text)
        };
        f.render_widget(Paragraph::new(Line::from(vec![prompt, body])).block(block), area);
        if cursor {
            f.set_cursor_position(Position::new(inner.x + used + col as u16, inner.y));
        }
    }

    fn draw_scope(&self, f: &mut Frame, area: Rect) {
        let installed = &self.library.installed;
        if installed.len() < 2 || area.height < 3 {
            return;
        }
        let y = area.bottom() - 1;
        let mut x = area.x + 2;
        let limit = area.right().saturating_sub(2);
        let label = " in: ";
        f.render_widget(Paragraph::new(Span::styled(label, dim())), Rect::new(x, y, 5, 1));
        x += 5;
        let chips = std::iter::once((None, "all".to_string()))
            .chain(installed.iter().enumerate().map(|(i, d)| (Some(i), d.to_string())));
        for (n, (i, name)) in chips.enumerate() {
            let on = match i {
                None => self.scope.is_empty(),
                Some(i) => self.scope.contains(&installed[i]),
            };
            let sep = if n == 0 { "" } else { " · " };
            let w = (sep.chars().count() + name.chars().count()) as u16;
            if x + w + 2 > limit {
                f.render_widget(Paragraph::new(Span::styled(" …", dim())), Rect::new(x, y, 2, 1));
                break;
            }
            let style = if on { accent().add_modifier(Modifier::BOLD | Modifier::UNDERLINED) } else { dim() };
            let line = Line::from(vec![Span::styled(sep, dim()), Span::styled(name.clone(), style)]);
            f.render_widget(Paragraph::new(line), Rect::new(x, y, w, 1));
            let sep_w = sep.chars().count() as u16;
            self.region(Rect::new(x + sep_w, y, w - sep_w, 1), Action::Scope(i));
            x += w;
        }
        f.render_widget(Paragraph::new(Span::styled(" ", dim())), Rect::new(x, y, 1, 1));
    }

    fn toggle_scope(&mut self, i: Option<usize>) {
        match i.and_then(|i| self.library.installed.get(i).cloned()) {
            None => self.scope.clear(),
            Some(d) => {
                if let Some(at) = self.scope.iter().position(|s| *s == d) {
                    self.scope.remove(at);
                } else {
                    self.scope.push(d);
                }
            }
        }
    }

    fn cycle_scope(&mut self) {
        let all = &self.library.installed;
        let next = match self.scope.as_slice() {
            [one] => all.iter().position(|d| d == one).map(|i| i + 1),
            _ => Some(0),
        };
        self.scope = next.and_then(|i| all.get(i).cloned()).into_iter().collect();
    }

    pub(crate) fn tabs(&self, area: Rect, focused: bool) -> Line<'static> {
        let tabs = [
            (Screen::Search, '¹', "search"),
            (Screen::Docsets, '²', "docsets"),
            (Screen::Settings, '³', "settings"),
        ];
        let parts = tabs
            .iter()
            .map(|(screen, sup, name)| {
                let style =
                    if self.screen == *screen { accent().add_modifier(Modifier::BOLD) } else { Style::new() };
                Seg::new(format!("{sup}{name}")).key(*sup).style(style)
            })
            .collect();
        let (line, spots) = segs(parts, focused);
        for ((screen, ..), (x, w)) in tabs.iter().zip(spots) {
            self.region(Rect::new(area.x + 1 + x, area.y, w, 1), Action::Tab(*screen));
        }
        line
    }

    pub(crate) fn status(&self, focused: bool, extra: Option<String>) -> Line<'static> {
        let mut parts = vec![];
        if let Some(e) = extra {
            parts.push(Seg::new(e).style(accent().add_modifier(Modifier::BOLD)));
        }
        if !self.jobs.is_idle() {
            parts.push(Seg::new(format!("{} working", spinner())).style(render::warn()));
        }
        if self.semantic {
            parts.push(Seg::new("semantic"));
        }
        let n = self.library.installed.len();
        parts.push(Seg::new(format!("{n} docset{}", if n == 1 { "" } else { "s" })).style(dim()));
        parts.push(Seg::new("^O tabs").key('^').style(dim()));
        let (mut line, _) = segs(parts, focused);
        line.spans.push(Span::styled("─", frame(focused)));
        line.right_aligned()
    }

    fn draw_search(&self, f: &mut Frame, area: Rect) {
        let [search, body, help] =
            Layout::vertical([Constraint::Length(5), Constraint::Min(3), Constraint::Length(1)]).areas(area);
        let searching = self.focus == Focus::Results;
        let split = self.settings.split;
        let (results, page) = match self.settings.layout {
            Arrangement::Side => {
                let [r, p] =
                    Layout::horizontal([Constraint::Percentage(split), Constraint::Min(10)]).areas(body);
                (Some(r), Some(p))
            }
            Arrangement::Stacked => {
                let [r, p] =
                    Layout::vertical([Constraint::Percentage(split), Constraint::Min(4)]).areas(body);
                (Some(r), Some(p))
            }
            Arrangement::Page if searching => (Some(body), None),
            Arrangement::Page => (None, Some(body)),
        };
        self.geo.borrow_mut().body = body;

        let mode = self
            .settings
            .vim
            .then(|| if searching && !self.normal { "INSERT" } else { "NORMAL" }.to_string())
            .or_else(|| (searching && self.normal).then(|| "browse".to_string()));
        let search_block = border(searching)
            .title(self.tabs(search, searching))
            .title_top(self.status(searching, mode))
            .padding(Padding::new(1, 1, 1, 1));
        let typing = searching && !self.normal;
        let placeholder = if typing {
            "search the docs: os.ReadFile, ruby hash, how to sort a slice"
        } else if self.normal {
            "/ or any letter to type · 1 2 3 tabs · c clears"
        } else {
            "Tab or a click returns here"
        };
        self.draw_input(f, search, &self.input, placeholder, search_block, typing);
        self.region(search.inner(Margin { vertical: 1, horizontal: 1 }), Action::Search);
        self.draw_scope(f, search);

        if let Some(results) = results {
            self.draw_results(f, results, searching);
        } else {
            self.geo.borrow_mut().results = Rect::default();
        }
        match (page, &self.page) {
            (Some(area), Some(p)) => self.draw_page(f, area, p),
            (Some(area), None) => {
                self.geo.borrow_mut().height = 0;
                let empty = self.library.installed.is_empty();
                f.render_widget(Paragraph::new(hint(empty)).block(border(false)), area);
            }
            (None, _) => {}
        }
        if let (Some(r), Some(p)) = (results, page) {
            let divider = match self.settings.layout {
                Arrangement::Stacked => Rect::new(p.x, r.bottom().saturating_sub(1), p.width, 2),
                _ => Rect::new(r.right().saturating_sub(1), p.y, 2, p.height),
            };
            self.region(divider, Action::Divider);
        }

        let keys: &[(&str, &str, Option<KeyCode>)] = if searching && self.normal {
            &[
                ("↑↓", "select", None),
                ("Enter", "read", Some(KeyCode::Enter)),
                ("1 2 3", "tabs", None),
                ("/", "type", Some(KeyCode::Char('/'))),
                ("c", "clear", Some(KeyCode::Char('c'))),
                ("Esc", "menu", Some(KeyCode::Esc)),
                ("q", "quit", Some(KeyCode::Char('q'))),
            ]
        } else if searching {
            &[
                ("↑↓", "select", None),
                ("Enter", "read", Some(KeyCode::Enter)),
                ("Esc", "leave input", Some(KeyCode::Esc)),
                ("^D/^U", "scroll", None),
                ("^O", "tabs", None),
                ("?", "help", Some(KeyCode::F(1))),
            ]
        } else {
            &[
                ("Space/b", "page", Some(KeyCode::Char(' '))),
                ("/", "find", Some(KeyCode::Char('/'))),
                ("H/L", "back/fwd", Some(KeyCode::Char('H'))),
                ("]/[", "heading", Some(KeyCode::Char(']'))),
                ("o", "outline", Some(KeyCode::Char('o'))),
                ("v", "layout", Some(KeyCode::Char('v'))),
                ("+/-", "resize", Some(KeyCode::Char('+'))),
                ("Tab/Esc", "search", Some(KeyCode::Tab)),
                ("?", "help", Some(KeyCode::Char('?'))),
            ]
        };
        if self.find.open || (!searching && !self.find.hits.is_empty()) {
            self.draw_find(f, help);
        } else {
            self.footer(f, help, keys);
        }
    }

    fn draw_find(&self, f: &mut Frame, area: Rect) {
        let label = " / ";
        let count = match self.find.hits.len() {
            0 if self.find.input.is_empty() => String::new(),
            0 => " no match ".to_string(),
            n => format!(" {}/{n} ", self.find.current + 1),
        };
        let keys = if self.find.open {
            "Enter done · ↑↓ prev/next · Esc close · Tab search"
        } else {
            "n/N next/prev · Esc clear · / new · Tab search"
        };
        let w =
            area.width.saturating_sub((label.len() + count.len() + keys.chars().count() + 4) as u16) as usize;
        let (text, col) = self.find.input.view(w.max(4));
        let line = Line::from(vec![
            Span::styled(label, render::selected()),
            Span::raw(" "),
            Span::raw(format!("{text:<w$}")),
            Span::styled(count, render::warn()),
            Span::styled(format!(" {keys}"), dim()),
        ]);
        f.render_widget(Paragraph::new(line), area);
        if self.find.open {
            f.set_cursor_position(Position::new(area.x + label.len() as u16 + 1 + col as u16, area.y));
        }
    }

    fn draw_results(&self, f: &mut Frame, area: Rect, searching: bool) {
        let row = area.width.saturating_sub(5) as usize;
        let details = self.settings.details;
        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|i| {
                let mut lines = vec![result_line(i, row)];
                if details {
                    lines.push(Line::styled(format!("  {}", cut(&snippet(i), row.saturating_sub(2))), dim()));
                }
                ListItem::new(lines)
            })
            .collect();
        let mut state = ListState::default().with_selected((!self.items.is_empty()).then_some(self.selected));
        let count = |n: usize| Seg::new(n.to_string()).style(dim());
        let parts = match self.items.first() {
            None => vec![Seg::new("results")],
            Some(Item::Recent(_) | Item::Saved(_)) => {
                let saved = self.items.iter().filter(|i| matches!(i, Item::Saved(_))).count();
                let recent = self.items.len() - saved;
                let mut p = vec![];
                if saved > 0 {
                    p.extend([Seg::new("bookmarks"), count(saved)]);
                }
                if recent > 0 {
                    p.extend([Seg::new("recent"), count(recent)]);
                }
                p
            }
            Some(_) => vec![Seg::new("results"), count(self.items.len())],
        };
        let (title, _) = segs(parts, searching);
        let block = border(searching).title(title).padding(Padding::horizontal(1));
        let inner = block.inner(area);
        let list = List::new(items).block(block).highlight_style(render::selected()).highlight_symbol("▌");
        f.render_stateful_widget(list, area, &mut state);
        let height = if details { 2 } else { 1 };
        let mut y = inner.y;
        for i in state.offset()..self.items.len() {
            if y + height > inner.bottom() {
                break;
            }
            self.region(Rect::new(inner.x, y, inner.width, height), Action::Result(i));
            y += height;
        }
        self.geo.borrow_mut().results = area;
    }

    fn draw_page(&self, f: &mut Frame, area: Rect, page: &Page) {
        let reading = self.focus == Focus::Page;
        let show_outline = self.settings.outline && area.width >= 90 && area.height >= 8;
        let (area, outline) = if show_outline {
            let [a, o] = Layout::horizontal([Constraint::Min(40), Constraint::Length(32)]).areas(area);
            (a, Some(o))
        } else {
            (area, None)
        };
        self.region(area, Action::Page);
        let probe = border(reading).padding(Padding::horizontal(1));
        let width = probe.inner(area).width as usize;
        let height = probe.inner(area).height as usize;
        let key = format!("{}/{}", page.docset, page.path);

        let mut cache = self.cache.borrow_mut();
        let fresh = cache.as_ref().is_some_and(|c| c.key == key && c.raw == self.raw && c.width == width);
        if !fresh {
            let doc =
                if self.raw { render::raw(&page.markdown) } else { render::rendered(&page.markdown, width) };
            let mut tops = Vec::with_capacity(doc.lines.len() + 1);
            let mut sum = 0;
            tops.push(0);
            for line in &doc.lines {
                sum +=
                    Paragraph::new(line.clone()).wrap(Wrap { trim: false }).line_count(width as u16).max(1);
                tops.push(sum);
            }
            *cache = Some(Rendered { key, raw: self.raw, width, doc, tops });
        }
        let r = cache.as_ref().unwrap();

        let line = match self.anchor_offset {
            Some(offset) => Some(render::line_for_offset(&r.doc, offset)),
            None => anchor_line(&r.doc, &self.anchor),
        };
        let base = line.map_or(0, |n| r.tops[n]) as i64;
        let total = *r.tops.last().unwrap_or(&0) as i64;
        let max_top = (total - height as i64).max(0);
        let headings: Vec<(String, i64)> =
            r.doc.headings.iter().map(|(h, n)| (inline(h), r.tops[*n] as i64)).collect();
        let levels = r.doc.levels.clone();
        {
            let mut g = self.geo.borrow_mut();
            g.base = base;
            g.max_top = max_top;
            g.height = height as i64;
            g.headings = headings.clone();
        }
        let top = self.top();

        let saved = self.is_bookmarked();
        let mut name = page.title.clone();
        if let Some((h, _)) = headings.iter().rev().find(|(_, t)| *t <= top)
            && *h != page.title
        {
            name = format!("{} › {}", page.title, cut(h, 40));
        }
        let mut parts = vec![
            Seg::new(if saved { "★" } else { "☆" }).style(if saved { render::warn() } else { dim() }),
            Seg::new(name).style(accent().add_modifier(Modifier::BOLD)),
            Seg::new(page.docset.to_string()).style(dim()),
        ];
        if self.raw {
            parts.push(Seg::new("markdown").style(render::warn()));
        }
        let (title, spots) = segs(parts, reading);
        if let Some((x, w)) = spots.first() {
            self.region(Rect::new(area.x + 1 + x, area.y, *w, 1), Action::Bookmark);
        }
        let position = match (max_top, top) {
            (0, _) => "all".to_string(),
            (m, t) if t >= m => "end".to_string(),
            (m, t) => format!("{}%", t * 100 / m),
        };
        let (mut pos, _) = segs(vec![Seg::new(position).style(dim())], reading);
        pos.spans.push(Span::styled("─", frame(reading)));
        let block =
            border(reading).title(title).title_top(pos.right_aligned()).padding(Padding::horizontal(1));
        let needle = self.find.input.as_str().to_lowercase();
        let mut lines: Vec<Line<'static>> = if self.find.hits.is_empty() {
            r.doc.lines.clone()
        } else {
            let current = self.find.hits.get(self.find.current).copied();
            r.doc
                .lines
                .iter()
                .enumerate()
                .map(|(n, l)| {
                    if self.find.hits.binary_search(&n).is_ok() {
                        reader::highlight(l, &needle, Some(n) == current)
                    } else {
                        l.clone()
                    }
                })
                .collect()
        };
        let inner = probe.inner(area);
        let row = |line: usize| -> Option<u16> {
            let y = *r.tops.get(line)? as i64 - top;
            (0..height as i64).contains(&y).then(|| inner.y + y as u16)
        };
        let page_key = format!("{}/{}", page.docset, page.path);
        for (i, b) in r.doc.blocks.iter().enumerate() {
            let copied = self
                .copied
                .as_ref()
                .is_some_and(|(k, n, t)| *k == page_key && *n == i && t.elapsed().as_millis() < 1500);
            let (header, copy) = render::block_header(&b.lang, width, copied);
            if copied && let Some(l) = lines.get_mut(b.line) {
                *l = header;
            }
            if let Some(y) = row(b.line) {
                let x = inner.x + copy.0 as u16;
                self.region(Rect::new(x, y, (copy.1 - copy.0) as u16, 1), Action::Copy(i));
            }
        }
        for (i, l) in r.doc.links.iter().enumerate() {
            if self.link == Some(i)
                && let Some(line) = lines.get_mut(l.line)
            {
                *line = reader::patch(line, l.start, l.end, render::selected());
            }
            if let Some(y) = row(l.line) {
                let x = inner.x + l.start as u16;
                self.region(Rect::new(x, y, (l.end - l.start) as u16, 1), Action::Link(i));
            }
        }
        let para = Paragraph::new(lines).wrap(Wrap { trim: false }).block(block).scroll((top as u16, 0));
        f.render_widget(para, area);
        if max_top > 0 {
            let mut state =
                ScrollbarState::new(max_top as usize).position(top as usize).viewport_content_length(height);
            let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight).begin_symbol(None).end_symbol(None);
            let track = area.inner(Margin { vertical: 1, horizontal: 0 });
            f.render_stateful_widget(bar, track, &mut state);
            let hit = Rect::new(track.right().saturating_sub(1), track.y, 1, track.height);
            self.region(hit, Action::Scrollbar(hit));
        }
        if let Some(o) = outline {
            self.draw_outline(f, o, &headings, &levels, top);
        }
    }

    fn draw_outline(&self, f: &mut Frame, area: Rect, headings: &[(String, i64)], levels: &[u8], top: i64) {
        let current = headings.iter().rposition(|(_, t)| *t <= top);
        let width = area.width.saturating_sub(3) as usize;
        let base = levels.iter().copied().min().unwrap_or(1);
        let items: Vec<ListItem> = headings
            .iter()
            .enumerate()
            .map(|(n, (h, _))| {
                let depth = levels.get(n).map_or(0, |l| l.saturating_sub(base)) as usize;
                let indent = "  ".repeat(depth.min(4));
                let style = if depth == 0 { Style::new().add_modifier(Modifier::BOLD) } else { dim() };
                ListItem::new(Line::styled(
                    format!("{indent}{}", cut(h, width.saturating_sub(indent.len()))),
                    style,
                ))
            })
            .collect();
        let (t, _) = segs(vec![Seg::new("outline").key('o')], false);
        let block = border(false).title(t);
        let inner = block.inner(area);
        let offset = current.map_or(0, |c| c.saturating_sub(inner.height as usize / 2));
        let mut state = ListState::default().with_selected(current).with_offset(offset);
        let list = List::new(items)
            .block(block)
            .highlight_style(accent().add_modifier(Modifier::BOLD))
            .highlight_symbol("›");
        f.render_stateful_widget(list, area, &mut state);
        for (n, (_, t)) in headings.iter().enumerate().skip(state.offset()) {
            let y = inner.y + (n - state.offset()) as u16;
            if y >= inner.bottom() {
                break;
            }
            self.region(Rect::new(inner.x, y, inner.width, 1), Action::Jump(*t));
        }
        self.geo.borrow_mut().outline = area;
    }
}

const HELP: &[(&str, &[(&str, &str)])] = &[
    (
        "Search",
        &[
            ("type", "search as you type; `ruby hash` or `ruby:hash` = one docset"),
            ("↑↓  ^N/^P", "select a result"),
            ("Enter  Tab", "read the page"),
            ("^D/^U  PgDn/PgUp", "scroll the page half / full"),
            ("Shift+↑↓", "scroll the page one line"),
            ("←→  Alt+←→", "move the cursor by char / word"),
            ("^W  Alt+⌫", "delete a word"),
            (
                "Esc",
                "leave the search box: then 1/2/3 switch tabs, c clears, / or a letter types again; Esc again opens the menu",
            ),
            ("empty query", "lists bookmarks and recent pages"),
            ("^S  click chips", "search in one docset or in a few (under the search box)"),
        ],
    ),
    (
        "Reader",
        &[
            ("j/k  ↑↓", "one line"),
            ("d/u  ^D/^U", "half a page"),
            ("Space/b  PgDn/PgUp", "full page"),
            ("g/G  Home/End", "top / end"),
            ("]/[", "next / previous heading"),
            ("n/p", "next / previous result"),
            ("/  n/N", "find in the page, next / previous match"),
            ("y  click ⧉", "copy a code block"),
            ("f/F Enter  click", "select the next / previous link, follow it"),
            ("m  click ☆", "bookmark the page"),
            ("H/L  Alt+←→  ⌫", "back / forward through pages you read"),
            ("Esc  Tab  ^L  click", "back to the search box"),
            ("o", "outline on / off"),
            ("v", "layout: side by side / stacked / page only"),
            ("+/-", "resize the results panel"),
            ("q", "quit"),
        ],
    ),
    (
        "Docsets",
        &[
            ("Enter  click Install", "download the docset now; a panel shows the progress"),
            ("d  click remove", "remove the docset after a y/n question"),
            ("a", "install the docs for this folder (first run)"),
            ("u", "update all installed docsets"),
            ("/", "filter the catalog"),
            ("s", "semantic search on / off"),
        ],
    ),
    (
        "Everywhere",
        &[
            (
                "Alt+1/2/3  ^O",
                "tabs ¹search ²docsets ³settings; 1/2/3 when not typing; ^O goes to the next tab",
            ),
            ("^R", "rendered / raw markdown"),
            ("?  F1", "this help (? in search only when the query is empty)"),
            ("^C", "quit"),
            ("mouse", "click tabs, results, outline, hints; drag the border and the scrollbar"),
        ],
    ),
];

fn draw_help(f: &mut Frame) {
    let mut lines = vec![];
    for (group, rows) in HELP {
        lines.push(Line::styled(format!(" {group}"), accent().add_modifier(Modifier::BOLD)));
        for (k, d) in *rows {
            lines.push(Line::from(vec![
                Span::styled(format!("   {k:<20}"), accent()),
                Span::raw(d.to_string()),
            ]));
        }
        lines.push(Line::raw(""));
    }
    lines.push(Line::styled(" Press any key to close", dim()));
    let area = f.area();
    let h = (lines.len() as u16 + 2).min(area.height);
    let w = 84.min(area.width);
    let rect = Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h);
    f.render_widget(Clear, rect);
    let (t, _) = segs(vec![Seg::new("keys")], true);
    f.render_widget(Paragraph::new(lines).block(border(true).title(t)), rect);
}

pub fn outdated_notice(app: &App) -> anyhow::Result<Option<String>> {
    let old = app.outdated()?;
    Ok((!old.is_empty()).then(|| {
        let names: Vec<String> = old.iter().map(|d| d.to_string()).collect();
        format!("{} use an old data format. Press Ctrl+O, then u to update", names.join(", "))
    }))
}

pub(crate) fn spinner() -> char {
    let frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    let ms =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
    frames[(ms / 100) as usize % frames.len()]
}

fn border(focused: bool) -> Block<'static> {
    Block::bordered().border_type(BorderType::Plain).border_style(frame(focused))
}

fn frame(focused: bool) -> Style {
    if focused { accent() } else { dim() }
}

pub(crate) struct Seg {
    pub text: String,
    pub key: Option<char>,
    pub style: Style,
}

impl Seg {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), key: None, style: Style::new() }
    }

    pub fn key(mut self, c: char) -> Self {
        self.key = Some(c);
        self
    }

    pub fn style(mut self, s: Style) -> Self {
        self.style = s;
        self
    }
}

pub(crate) fn segs(parts: Vec<Seg>, focused: bool) -> (Line<'static>, Vec<(u16, u16)>) {
    let edge = frame(focused);
    let mut spans = Vec::new();
    let mut spots = Vec::new();
    let mut x = 0u16;
    for seg in parts {
        spans.push(Span::styled("─", edge));
        x += 1;
        spans.push(Span::styled("┐", edge));
        x += 1;
        let start = x;
        let mut hot = seg.key;
        let mut buf = String::new();
        for c in seg.text.chars() {
            if hot == Some(c) {
                if !buf.is_empty() {
                    spans.push(Span::styled(std::mem::take(&mut buf), seg.style));
                }
                spans.push(Span::styled(c.to_string(), render::hotkey()));
                hot = None;
            } else {
                buf.push(c);
            }
        }
        if !buf.is_empty() {
            spans.push(Span::styled(buf, seg.style));
        }
        x += seg.text.chars().count() as u16;
        spots.push((start, x - start));
        spans.push(Span::styled("┌", edge));
        x += 1;
    }
    (Line::from(spans), spots)
}

fn cut(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else if max == 0 {
        String::new()
    } else {
        let mut out: String = s.chars().take(max - 1).collect();
        out.push('…');
        out
    }
}

fn result_line(item: &Item, width: usize) -> Line<'static> {
    let (mark, title, trail, badge) = match item {
        Item::Symbol(e) => ("ƒ ", e.name.clone(), e.kind.clone(), e.docset.to_string()),
        Item::Recent(v) => ("↺ ", v.title.clone(), v.anchor.clone(), v.docset.to_string()),
        Item::Saved(v) => ("★ ", v.title.clone(), v.anchor.clone(), v.docset.to_string()),
        Item::Section(h) => {
            let mut hs: Vec<String> = h.headings.iter().map(|x| inline(x)).collect();
            let title = hs.pop().unwrap_or_else(|| h.path.clone());
            ("§ ", title, hs.join(" › "), h.docset.to_string())
        }
    };
    let badge_len = badge.chars().count();
    let avail = width.saturating_sub(2 + badge_len + 1);
    let title = cut(&title, avail);
    let room = avail.saturating_sub(title.chars().count() + 2);
    let trail = if room >= 4 && !trail.is_empty() { cut(&trail, room) } else { String::new() };
    let used = 2 + title.chars().count() + if trail.is_empty() { 0 } else { 2 + trail.chars().count() };
    let pad = width.saturating_sub(used + badge_len);
    let mut spans = vec![Span::styled(mark, accent()), Span::raw(title)];
    if !trail.is_empty() {
        spans.push(Span::styled(format!("  {trail}"), dim()));
    }
    spans.push(Span::raw(" ".repeat(pad)));
    spans.push(Span::styled(badge, dim()));
    Line::from(spans)
}

fn snippet(item: &Item) -> String {
    match item {
        Item::Symbol(e) => format!("{} · {}", e.kind, e.path),
        Item::Recent(v) | Item::Saved(v) => v.path.clone(),
        Item::Section(h) => {
            let body: Vec<&str> = h.text.lines().filter(|l| !l.trim_start().starts_with('#')).collect();
            let text = inline(&body.join(" "));
            let words: Vec<&str> =
                text.split_whitespace().filter(|w| !w.starts_with("```")).take(40).collect();
            words.join(" ")
        }
    }
}

fn hint(empty: bool) -> Vec<Line<'static>> {
    if empty {
        return vec![
            Line::raw(""),
            Line::styled("  No docsets yet.", Style::new().add_modifier(Modifier::BOLD)),
            Line::raw(""),
            Line::styled("  Press Ctrl+O to pick docs from the DevDocs catalog.", dim()),
        ];
    }
    vec![
        Line::raw(""),
        Line::styled("  Type to search the installed docs.", Style::new().add_modifier(Modifier::BOLD)),
        Line::raw(""),
        Line::styled("  push            symbols and sections", dim()),
        Line::styled("  rust:push       only in the rust docset", dim()),
        Line::raw(""),
        Line::styled("  Ctrl+O          install, update and remove docsets", dim()),
        Line::styled("  ?               all keys", dim()),
    ]
}

fn heading_at(md: &str, offset: usize) -> String {
    let offset = offset.min(md.len());
    let start = md[..offset].rfind('\n').map_or(0, |i| i + 1);
    let end = md[offset..].find('\n').map_or(md.len(), |i| offset + i);
    let line = md[start..end].trim_start_matches('#').trim().trim_end_matches('#').trim();
    dq_core::plain_inline(line).replace('`', "").trim().to_string()
}

fn last_segment(name: &str) -> &str {
    name.rsplit([':', '.', '#', '/', ' ']).find(|s| !s.is_empty()).unwrap_or(name)
}

fn anchor_line(doc: &Doc, anchor: &str) -> Option<usize> {
    if anchor.is_empty() {
        return None;
    }
    let target = anchor.to_lowercase();
    let norm = |h: &str| inline(h).to_lowercase();
    doc.headings
        .iter()
        .find(|(h, _)| norm(h) == target)
        .or_else(|| doc.headings.iter().find(|(h, _)| norm(h).contains(&target)))
        .map(|(_, n)| *n)
}

pub async fn run(app: App, remote: Remote, setup: bool) -> anyhow::Result<()> {
    use ratatui::crossterm::event::{
        DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    };
    use ratatui::crossterm::execute;
    let app = Arc::new(app);
    let mut ui = Ui::with_remote(remote);
    ui.start(&app, &std::env::current_dir()?)?;
    if setup {
        ui.setup();
    }
    let mut terminal = ratatui::init();
    execute!(std::io::stdout(), EnableBracketedPaste)?;
    let mut mouse = false;
    let result = async {
        loop {
            if ui.settings.mouse != mouse {
                mouse = ui.settings.mouse;
                if mouse {
                    execute!(std::io::stdout(), EnableMouseCapture)?;
                } else {
                    execute!(std::io::stdout(), DisableMouseCapture)?;
                }
            }
            terminal.draw(|f| ui.draw(f))?;
            if event::poll(Duration::from_millis(100))? {
                let quit = match event::read()? {
                    Event::Key(key) if key.kind != KeyEventKind::Release => ui.key(&app, key).await?,
                    Event::Paste(text) => {
                        ui.paste(&app, &text).await?;
                        false
                    }
                    Event::Mouse(m) => ui.mouse(&app, m).await?,
                    _ => false,
                };
                if quit {
                    return anyhow::Ok(());
                }
            }
            if let Some(done) = ui.jobs.poll(&app).await {
                ui.apply(&app, done).await?;
            }
        }
    }
    .await;
    let _ = execute!(std::io::stdout(), DisableBracketedPaste, DisableMouseCapture);
    ratatui::restore();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_matches_escaped_and_linked_headings() {
        let doc = render::raw("# Package http\n\ntext\n\n### func (\\*Client) [Get](#Client.Get)\n\nbody");
        assert_eq!(anchor_line(&doc, &inline("func (\\*Client) Get")), Some(4));
        assert_eq!(anchor_line(&doc, "nothing"), None);
    }

    fn plain(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn section(headings: &[&str], docset: &str) -> Item {
        Item::Section(Hit {
            chunk: dq_core::ChunkId("c".into()),
            docset: dq_core::DocsetId::new(docset),
            path: "p".into(),
            headings: headings.iter().map(|h| h.to_string()).collect(),
            text: String::new(),
            score: 1.0,
        })
    }

    #[test]
    fn result_line_puts_the_last_heading_first_and_the_docset_on_the_right() {
        let line = result_line(&section(&["class Hash", "Methods", "merge"], "ruby~4.0"), 50);
        let text = plain(&line);
        assert_eq!(text.chars().count(), 50, "{text:?}");
        assert!(text.starts_with("§ merge  class Hash › Methods"), "{text:?}");
        assert!(text.ends_with("ruby~4.0"), "{text:?}");
    }

    #[test]
    fn result_line_cuts_long_trails_with_an_ellipsis() {
        let long = "Ruby Box - Ruby's in-process separation of Classes and Modules";
        let text = plain(&result_line(&section(&[long, "Keys"], "ruby~4.0"), 40));
        assert_eq!(text.chars().count(), 40, "{text:?}");
        assert!(text.starts_with("§ Keys  Ruby Box"), "{text:?}");
        assert!(text.contains('…'), "{text:?}");
        assert!(text.ends_with("ruby~4.0"), "{text:?}");
    }

    #[test]
    fn inline_links_show_only_their_text() {
        assert_eq!(inline("[Get](#Get), [Head](https://x.y/z) and `a[0](b)`"), "Get, Head and `a[0](b)`");
        assert_eq!(inline("a \\* b [x]"), "a * b [x]");
    }
}
