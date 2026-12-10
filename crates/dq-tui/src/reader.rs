use crate::input::Input;
use crate::{Focus, Item, Ui};
use dq_app::App;
use dq_core::DocsetId;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use std::path::PathBuf;

const RECENT: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Visit {
    pub docset: DocsetId,
    pub path: String,
    pub title: String,
    pub anchor: String,
    #[serde(default)]
    pub anchor_offset: Option<usize>,
    #[serde(default)]
    pub scroll: i32,
}

impl Visit {
    fn same_page(&self, other: &Visit) -> bool {
        self.docset == other.docset && self.path.split('#').next() == other.path.split('#').next()
    }
}

#[derive(Default)]
pub struct History {
    pub back: Vec<Visit>,
    pub forward: Vec<Visit>,
    pub reading: Option<Visit>,
    pub recent: Vec<Visit>,
    pub bookmarks: Vec<Visit>,
    pub path: Option<PathBuf>,
}

impl History {
    pub fn load(dir: &std::path::Path) -> Self {
        let read = |name: &str| -> Vec<Visit> {
            std::fs::read(dir.join(name))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default()
        };
        Self {
            recent: read("recent.json"),
            bookmarks: read("bookmarks.json"),
            path: Some(dir.to_path_buf()),
            ..Default::default()
        }
    }

    fn save(&self, name: &str, list: &[Visit]) {
        if let Some(dir) = &self.path
            && let Ok(json) = serde_json::to_vec(list)
        {
            let _ = std::fs::write(dir.join(name), json);
        }
    }

    fn remember(&mut self, v: &Visit) {
        self.recent.retain(|r| !r.same_page(v));
        self.recent.insert(0, Visit { scroll: 0, ..v.clone() });
        self.recent.truncate(RECENT);
        self.save("recent.json", &self.recent);
    }
}

#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub input: Input,
    pub hits: Vec<usize>,
    pub current: usize,
}

impl Ui {
    fn visit(&self) -> Option<Visit> {
        let page = self.page.as_ref()?;
        let item = match self.items.get(self.selected) {
            Some(Item::Symbol(e)) => Some(e.path.clone()),
            Some(Item::Section(h)) => Some(h.path.clone()),
            Some(Item::Recent(v) | Item::Saved(v)) => Some(v.path.clone()),
            None => None,
        };
        let path = item
            .filter(|p| p.split('#').next() == Some(page.path.as_str()))
            .unwrap_or_else(|| page.path.clone());
        Some(Visit {
            docset: page.docset.clone(),
            path,
            title: page.title.clone(),
            anchor: self.anchor.clone(),
            anchor_offset: self.anchor_offset,
            scroll: self.scroll,
        })
    }

    pub fn read(&mut self) {
        if self.page.is_none() {
            return;
        }
        self.focus = Focus::Page;
        let Some(v) = self.visit() else { return };
        self.record(v);
    }

    fn read_path(&mut self, path: String) {
        self.focus = Focus::Page;
        if let Some(v) = self.visit() {
            self.record(Visit { path, ..v });
        }
    }

    fn record(&mut self, v: Visit) {
        let h = &mut self.history;
        if let Some(prev) = h.reading.take()
            && !prev.same_page(&v)
        {
            h.back.push(prev);
            h.forward.clear();
        }
        h.remember(&v);
        h.reading = Some(v);
    }

    pub(crate) fn save_position(&mut self) {
        let scroll = self.scroll;
        let Some(page) = &self.page else { return };
        if let Some(r) = &mut self.history.reading
            && r.docset == page.docset
            && r.path.split('#').next() == Some(page.path.as_str())
        {
            r.scroll = scroll;
        }
    }

    pub(crate) async fn go(&mut self, app: &App, back: bool) -> anyhow::Result<()> {
        self.save_position();
        let h = &mut self.history;
        let next = if back { h.back.pop() } else { h.forward.pop() };
        let Some(next) = next else {
            self.notice = Some(if back { "No earlier page" } else { "No later page" }.into());
            return Ok(());
        };
        if let Some(cur) = h.reading.take() {
            if back { h.forward.push(cur) } else { h.back.push(cur) }
        }
        self.open_visit(app, &next)?;
        self.history.reading = Some(next);
        self.focus = Focus::Page;
        Ok(())
    }

    pub(crate) fn open_visit(&mut self, app: &App, v: &Visit) -> anyhow::Result<()> {
        self.page = app.page(&v.docset, &v.path)?;
        self.anchor = v.anchor.clone();
        self.anchor_offset = v.anchor_offset;
        self.scroll = v.scroll;
        self.find.hits.clear();
        self.link = None;
        Ok(())
    }

    fn page_key(&self) -> Option<String> {
        self.page.as_ref().map(|p| format!("{}/{}", p.docset, p.path))
    }

    fn visible(&self) -> (i64, i64) {
        let top = self.top();
        (top, top + self.geo.borrow().height.max(1))
    }

    pub(crate) fn copy_block(&mut self, i: usize) {
        let block = self.cache.borrow().as_ref().and_then(|r| r.doc.blocks.get(i).cloned());
        let Some(block) = block else { return };
        match (self.clipboard)(&block.text) {
            Ok(()) => {
                let n = block.text.lines().count();
                self.notice = Some(format!("Copied {n} line{} of code", if n == 1 { "" } else { "s" }));
                self.copied = self.page_key().map(|k| (k, i, std::time::Instant::now()));
            }
            Err(e) => self.notice = Some(format!("Could not copy: {e:#}")),
        }
    }

    pub(crate) fn copy_visible(&mut self) {
        let (top, bottom) = self.visible();
        let pick = {
            let cache = self.cache.borrow();
            let Some(r) = cache.as_ref() else { return };
            let row = |l: usize| r.tops.get(l).copied().unwrap_or(0) as i64;
            r.doc
                .blocks
                .iter()
                .position(|b| (top..bottom).contains(&row(b.line)))
                .or_else(|| r.doc.blocks.iter().rposition(|b| row(b.line) <= top))
        };
        match pick {
            Some(i) => self.copy_block(i),
            None => self.notice = Some("No code block on this page".into()),
        }
    }

    pub(crate) fn visible_links(&self) -> Vec<usize> {
        let (top, bottom) = self.visible();
        let cache = self.cache.borrow();
        let Some(r) = cache.as_ref() else { return vec![] };
        r.doc
            .links
            .iter()
            .enumerate()
            .filter(|(_, l)| (top..bottom).contains(&(r.tops.get(l.line).copied().unwrap_or(0) as i64)))
            .map(|(i, _)| i)
            .collect()
    }

    pub(crate) fn cycle_link(&mut self, forward: bool) {
        let links = self.visible_links();
        let at = self.link.and_then(|l| links.iter().position(|x| *x == l));
        let next = match (at, forward) {
            (None, true) => 0,
            (None, false) => links.len() - 1,
            (Some(i), true) => (i + 1) % links.len(),
            (Some(i), false) => (i + links.len() - 1) % links.len(),
        };
        self.link = links.get(next).copied();
    }

    pub(crate) async fn follow(&mut self, app: &App, i: usize) -> anyhow::Result<()> {
        let url = self.cache.borrow().as_ref().and_then(|r| r.doc.links.get(i).map(|l| l.url.clone()));
        let (Some(url), Some(page)) = (url, self.page.clone()) else { return Ok(()) };
        self.link = None;
        if url.contains("://") || url.starts_with("mailto:") {
            self.notice = Some(match (self.opener)(&url) {
                Ok(()) => format!("Opened {url} in the browser"),
                Err(_) => format!("Could not open {url}"),
            });
            return Ok(());
        }
        let target = resolve(&page.path, &url);
        let (path, frag) = match target.split_once('#') {
            Some((p, f)) => {
                (if p.is_empty() { page.path.clone() } else { p.to_string() }, Some(f.to_string()))
            }
            None => (target.clone(), None),
        };
        let Some(next) = app.page(&page.docset, &path)? else {
            self.notice = Some(format!("No page {path} in {}", page.docset));
            return Ok(());
        };
        self.save_position();
        self.anchor_offset = frag.as_deref().and_then(|f| next.anchor(f));
        self.anchor = frag.clone().unwrap_or_default();
        self.page = Some(next);
        self.scroll = 0;
        self.find.hits.clear();
        self.read_path(format!("{path}{}", frag.map(|f| format!("#{f}")).unwrap_or_default()));
        Ok(())
    }

    pub(crate) fn recent_items(&self) -> Vec<Item> {
        let h = &self.history;
        let saved = h.bookmarks.iter().cloned().map(Item::Saved);
        let recent = h
            .recent
            .iter()
            .filter(|r| !h.bookmarks.iter().any(|b| b.same_page(r)))
            .cloned()
            .map(Item::Recent);
        saved.chain(recent).collect()
    }

    pub(crate) fn is_bookmarked(&self) -> bool {
        self.visit().is_some_and(|v| self.history.bookmarks.iter().any(|b| b.same_page(&v)))
    }

    pub(crate) fn toggle_bookmark(&mut self) {
        let Some(v) = self.visit() else { return };
        let h = &mut self.history;
        if let Some(at) = h.bookmarks.iter().position(|b| b.same_page(&v)) {
            h.bookmarks.remove(at);
            self.notice = Some(format!("Removed the bookmark for {}", v.title));
        } else {
            self.notice = Some(format!("Bookmarked {}. An empty search lists bookmarks.", v.title));
            h.bookmarks.insert(0, Visit { scroll: 0, ..v });
        }
        let h = &self.history;
        h.save("bookmarks.json", &h.bookmarks);
        if self.input.is_empty() {
            let selected = self.selected;
            self.items = self.recent_items();
            self.selected = selected.min(self.items.len().saturating_sub(1));
        }
    }

    fn doc_lines(&self) -> (Vec<Line<'static>>, Vec<usize>) {
        self.cache.borrow().as_ref().map(|r| (r.doc.lines.clone(), r.tops.clone())).unwrap_or_default()
    }

    fn find_show(&mut self) {
        let (_, tops) = self.doc_lines();
        if let Some(line) = self.find.hits.get(self.find.current)
            && let Some(top) = tops.get(*line)
        {
            let h = self.geo.borrow().height;
            self.scroll_to(*top as i64 - h / 3);
        }
    }

    pub(crate) fn find_step(&mut self, forward: bool) {
        let n = self.find.hits.len();
        if n == 0 {
            return;
        }
        self.find.current =
            if forward { (self.find.current + 1) % n } else { (self.find.current + n - 1) % n };
        self.find_show();
    }

    pub(crate) fn find_key(&mut self, key: ratatui::crossterm::event::KeyEvent) {
        use ratatui::crossterm::event::KeyCode;
        match key.code {
            KeyCode::Esc => {
                self.find.open = false;
                self.find.hits.clear();
            }
            KeyCode::Enter => {
                self.find.open = false;
                if self.find.hits.is_empty() {
                    self.find.input.clear();
                }
            }
            KeyCode::Down => self.find_step(true),
            KeyCode::Up => self.find_step(false),
            KeyCode::Tab | KeyCode::BackTab => {
                self.find.open = false;
                self.focus = Focus::Results;
            }
            _ => {
                if self.find.input.key(key) == Some(true) {
                    let (lines, tops) = self.doc_lines();
                    self.find_update(&lines);
                    let top = self.top();
                    self.find.current = self
                        .find
                        .hits
                        .iter()
                        .position(|l| tops.get(*l).is_some_and(|t| *t as i64 >= top))
                        .unwrap_or(0);
                    self.find_show();
                }
            }
        }
    }

    pub(crate) fn find_update(&mut self, lines: &[Line<'static>]) {
        let needle = self.find.input.as_str().to_lowercase();
        self.find.hits = if needle.is_empty() {
            vec![]
        } else {
            lines
                .iter()
                .enumerate()
                .filter(|(_, l)| plain(l).to_lowercase().contains(&needle))
                .map(|(n, _)| n)
                .collect()
        };
        self.find.current = self.find.current.min(self.find.hits.len().saturating_sub(1));
    }
}

pub fn resolve(base: &str, url: &str) -> String {
    if url.starts_with('#') {
        return format!("{}{url}", base.split('#').next().unwrap_or(base));
    }
    let mut parts: Vec<&str> = if url.starts_with('/') {
        vec![]
    } else {
        base.split('#').next().unwrap_or(base).split('/').collect()
    };
    if !url.starts_with('/') {
        parts.pop();
    }
    for seg in url.trim_start_matches('/').split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

pub fn patch(line: &Line<'static>, start: usize, end: usize, style: Style) -> Line<'static> {
    let mut out = Vec::new();
    let mut at = 0;
    for span in &line.spans {
        let len = span.content.chars().count();
        let (a, b) = (start.clamp(at, at + len) - at, end.clamp(at, at + len) - at);
        if a == b {
            out.push(span.clone());
        } else {
            let chars: Vec<char> = span.content.chars().collect();
            for (s, e, st) in [(0, a, span.style), (a, b, span.style.patch(style)), (b, len, span.style)] {
                if s < e {
                    out.push(Span::styled(chars[s..e].iter().collect::<String>(), st));
                }
            }
        }
        at += len;
    }
    let mut l = Line::from(out).style(line.style);
    l.alignment = line.alignment;
    l
}

pub fn plain(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

pub fn highlight(line: &Line<'static>, needle: &str, current: bool) -> Line<'static> {
    let text = plain(line);
    let lower = text.to_lowercase();
    if needle.is_empty() || lower.len() != text.len() || !lower.contains(needle) {
        return line.clone();
    }
    let mut marks = vec![false; text.len()];
    let mut from = 0;
    while let Some(i) = lower[from..].find(needle) {
        let start = from + i;
        marks[start..start + needle.len()].iter_mut().for_each(|m| *m = true);
        from = start + needle.len().max(1);
    }
    let hit = if current {
        Style::new().fg(Color::Yellow).bg(Color::Reset).add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        Style::new().add_modifier(Modifier::REVERSED)
    };
    let mut out = Vec::new();
    let mut at = 0;
    for span in &line.spans {
        let s = span.content.as_ref();
        let mut chunk = String::new();
        let mut on = None;
        for (i, c) in s.char_indices() {
            let m = marks[at + i];
            if on.is_some_and(|o| o != m) {
                let style = if on == Some(true) { span.style.patch(hit) } else { span.style };
                out.push(Span::styled(std::mem::take(&mut chunk), style));
            }
            on = Some(m);
            chunk.push(c);
        }
        if !chunk.is_empty() {
            let style = if on == Some(true) { span.style.patch(hit) } else { span.style };
            out.push(Span::styled(chunk, style));
        }
        at += s.len();
    }
    let mut l = Line::from(out).style(line.style);
    l.alignment = line.alignment;
    l
}
