use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::Theme;
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

pub const ACCENTS: [(&str, Color); 12] = [
    ("term cyan", Color::Cyan),
    ("term green", Color::Green),
    ("term blue", Color::Blue),
    ("term magenta", Color::Magenta),
    ("term yellow", Color::Yellow),
    ("term red", Color::Red),
    ("teal", Color::Rgb(20, 184, 166)),
    ("amber", Color::Rgb(245, 158, 11)),
    ("rose", Color::Rgb(244, 63, 94)),
    ("sky", Color::Rgb(14, 165, 233)),
    ("violet", Color::Rgb(139, 92, 246)),
    ("lime", Color::Rgb(101, 163, 13)),
];

static ACCENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn set_accent(i: usize) {
    ACCENT.store(i.min(ACCENTS.len() - 1), std::sync::atomic::Ordering::Relaxed);
}

fn accent_color() -> Color {
    ACCENTS[ACCENT.load(std::sync::atomic::Ordering::Relaxed).min(ACCENTS.len() - 1)].1
}

pub fn accent() -> Style {
    Style::new().fg(accent_color())
}

pub fn hotkey() -> Style {
    accent().add_modifier(Modifier::BOLD)
}

pub fn dim() -> Style {
    Style::new().add_modifier(Modifier::DIM)
}

pub fn code() -> Style {
    Style::new().fg(Color::Magenta)
}

pub fn warn() -> Style {
    Style::new().fg(Color::Yellow)
}

pub fn selected() -> Style {
    Style::new()
        .fg(Color::Reset)
        .bg(Color::Reset)
        .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        .remove_modifier(Modifier::DIM | Modifier::UNDERLINED | Modifier::ITALIC)
}

pub struct Doc {
    pub lines: Vec<Line<'static>>,
    pub headings: Vec<(String, usize)>,
    pub levels: Vec<u8>,
    pub offsets: Vec<usize>,
    pub blocks: Vec<Block>,
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub line: usize,
    pub lang: String,
    pub text: String,
    pub copy: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub line: usize,
    pub start: usize,
    pub end: usize,
    pub url: String,
}

pub fn block_header(lang: &str, width: usize, copied: bool) -> (Line<'static>, (usize, usize)) {
    let left = if lang.is_empty() { "╭─".to_string() } else { format!("╭ {lang} ") };
    let label = if copied { "✓ copied" } else { "⧉ copy" };
    let used = left.chars().count() + label.chars().count() + 1;
    let fill = width.saturating_sub(used).max(1);
    let start = left.chars().count() + fill + 1;
    let line = Line::from(vec![
        Span::styled(left, dim()),
        Span::styled("─".repeat(fill), dim()),
        Span::raw(" "),
        Span::styled(label, accent().add_modifier(Modifier::BOLD)),
    ]);
    (line, (start, start + label.chars().count()))
}

pub fn line_for_offset(doc: &Doc, offset: usize) -> usize {
    let best = doc.offsets.iter().copied().filter(|o| *o <= offset).max().unwrap_or(0);
    doc.offsets.iter().position(|o| *o == best).unwrap_or(0)
}

pub fn rendered(md: &str, width: usize) -> Doc {
    let mut r = Renderer { width: width.max(20), ..Renderer::default() };
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for (event, range) in Parser::new_ext(md, opts).into_offset_iter() {
        r.pos = range.start;
        r.event(event);
    }
    r.flush();
    while r.lines.last().is_some_and(|l| l.width() == 0) {
        r.lines.pop();
    }
    let offsets = r.offsets_for_lines();
    wrap_doc(r, offsets)
}

fn wrap_doc(r: Renderer, offsets: Vec<usize>) -> Doc {
    let width = r.width;
    let mut lines = Vec::new();
    let mut first = Vec::with_capacity(r.lines.len());
    let mut rows: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut new_offsets = Vec::new();
    for (n, line) in r.lines.iter().enumerate() {
        first.push(lines.len());
        for (row, start, end, prefix) in wrap_line(line, width) {
            rows.push((n, start, end, prefix));
            new_offsets.push(offsets.get(n).copied().unwrap_or(0));
            lines.push(row);
        }
    }
    let at = |n: usize| first.get(n).copied().unwrap_or(lines.len());
    let headings = r.headings.into_iter().map(|(h, n)| (h, at(n))).collect();
    let blocks = r.blocks.into_iter().map(|b| Block { line: at(b.line), ..b }).collect();
    let mut links = Vec::new();
    for (n, s, e, url) in r.links {
        for (row, &(orig, rs, re, prefix)) in rows.iter().enumerate().skip(at(n)) {
            if orig != n {
                break;
            }
            if s < re && e > rs {
                let start = prefix + s.max(rs) - rs;
                let end = prefix + e.min(re) - rs;
                links.push(Link { line: row, start, end, url: url.clone() });
            }
        }
    }
    Doc { lines, headings, levels: r.levels, offsets: new_offsets, blocks, links }
}

fn continuation(line: &Line<'static>) -> Option<Span<'static>> {
    let first = line.spans.first()?;
    let c = first.content.as_ref();
    if !c.is_empty() && c.chars().all(|ch| ch == '│' || ch == ' ') {
        return Some(first.clone());
    }
    let marker = ["• ", "◦ ", "▪ ", ". "].iter().any(|m| c.ends_with(m));
    marker.then(|| Span::raw(" ".repeat(c.chars().count())))
}

fn wrap_line(line: &Line<'static>, width: usize) -> Vec<(Line<'static>, usize, usize, usize)> {
    let chars: Vec<(char, Style)> =
        line.spans.iter().flat_map(|s| s.content.chars().map(move |c| (c, s.style))).collect();
    if chars.len() <= width || width < 8 {
        return vec![(line.clone(), 0, chars.len(), 0)];
    }
    let cont = continuation(line);
    let indent = cont.as_ref().map_or(0, |c| c.content.chars().count());
    let mut out = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let prefix = if out.is_empty() { 0 } else { indent };
        let avail = width.saturating_sub(prefix).max(1);
        let mut end = (start + avail).min(chars.len());
        let mut next = end;
        if end < chars.len() && chars[end].0 == ' ' {
            next = end + 1;
        } else if end < chars.len()
            && let Some(sp) = (start + 1..end).rev().find(|i| chars[*i].0 == ' ')
        {
            end = sp;
            next = sp + 1;
        }
        let mut spans: Vec<Span<'static>> = Vec::new();
        if prefix > 0
            && let Some(c) = &cont
        {
            spans.push(c.clone());
        }
        let mut buf = String::new();
        let mut style = None;
        for (c, st) in &chars[start..end] {
            if style.is_some_and(|s| s != *st) {
                spans.push(Span::styled(std::mem::take(&mut buf), style.unwrap()));
            }
            style = Some(*st);
            buf.push(*c);
        }
        if !buf.is_empty() {
            spans.push(Span::styled(buf, style.unwrap_or_default()));
        }
        let mut row = Line::from(spans).style(line.style);
        row.alignment = line.alignment;
        out.push((row, start, end, prefix));
        start = next;
        while start < chars.len() && chars[start].0 == ' ' && start != 0 {
            start += 1;
        }
    }
    out
}

pub fn raw(md: &str) -> Doc {
    let mut lines = Vec::new();
    let mut headings = Vec::new();
    let mut levels = Vec::new();
    let mut offsets = Vec::new();
    let mut fence = false;
    let mut at = 0;
    for (n, l) in md.lines().enumerate() {
        offsets.push(at);
        at += l.len() + 1;
        if l.trim_start().starts_with("```") {
            fence = !fence;
        }
        let heading = !fence && l.starts_with('#');
        if heading {
            headings.push((l.trim_start_matches('#').trim().to_string(), n));
            levels.push(l.chars().take_while(|c| *c == '#').count() as u8);
        }
        let style = if heading { accent().add_modifier(Modifier::BOLD) } else { Style::new() };
        lines.push(Line::styled(l.to_string(), style));
    }
    Doc { lines, headings, levels, offsets, blocks: vec![], links: vec![] }
}

#[derive(Default)]
struct Renderer {
    width: usize,
    pos: usize,
    line_pos: Vec<usize>,
    lines: Vec<Line<'static>>,
    headings: Vec<(String, usize)>,
    levels: Vec<u8>,
    spans: Vec<Span<'static>>,
    styles: Vec<Style>,
    lists: Vec<Option<u64>>,
    item_prefix: Option<String>,
    quote: usize,
    block_start: Option<usize>,
    heading: Option<HeadingLevel>,
    code: Option<(String, String)>,
    table: Option<Table>,
    blocks: Vec<Block>,
    links: Vec<(usize, usize, usize, String)>,
    pending: Vec<(usize, usize, String)>,
    link_open: Option<(usize, String)>,
}

#[derive(Default)]
struct Table {
    rows: Vec<Vec<String>>,
    cell: String,
    header_rows: usize,
}

impl Renderer {
    fn offsets_for_lines(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.lines.len());
        let mut last = 0;
        for i in 0..self.lines.len() {
            last = self.line_pos.get(i).copied().unwrap_or(last);
            out.push(last);
        }
        out
    }

    fn mark(&mut self) {
        while self.line_pos.len() < self.lines.len() {
            let prev = self.line_pos.last().copied().unwrap_or(0);
            self.line_pos.push(prev);
        }
    }

    fn style(&self) -> Style {
        self.styles.iter().fold(Style::new(), |a, b| a.patch(*b))
    }

    fn chars(&self) -> usize {
        self.spans.iter().map(|s| s.content.chars().count()).sum()
    }

    fn push_line(&mut self, mut spans: Vec<Span<'static>>) -> usize {
        let mut shift = 0;
        if self.quote > 0 {
            spans.insert(0, Span::styled("│ ".repeat(self.quote), dim()));
            shift = self.quote * 2;
        }
        self.mark();
        self.line_pos.push(self.block_start.unwrap_or(self.pos));
        self.lines.push(Line::from(spans));
        shift
    }

    fn blank(&mut self) {
        if self.lines.last().is_some_and(|l| l.width() > 0) {
            self.lines.push(Line::default());
        }
    }

    fn flush(&mut self) {
        if self.spans.is_empty() && self.item_prefix.is_none() {
            return;
        }
        let mut spans = std::mem::take(&mut self.spans);
        let mut shift = 0;
        if let Some(prefix) = self.item_prefix.take() {
            shift = prefix.chars().count();
            spans.insert(0, Span::styled(prefix, accent()));
        }
        shift += self.push_line(spans);
        let line = self.lines.len() - 1;
        for (s, e, url) in std::mem::take(&mut self.pending) {
            self.links.push((line, s + shift, e + shift, url));
        }
        if let Some((s, _)) = &mut self.link_open {
            *s = 0;
        }
    }

    fn text(&mut self, t: &str) {
        if let Some(table) = &mut self.table {
            table.cell.push_str(t);
        } else if let Some((_, buf)) = &mut self.code {
            buf.push_str(t);
        } else {
            let style = self.style();
            self.spans.push(Span::styled(t.to_string(), style));
        }
    }

    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => self.text(&t),
            Event::Code(t) => {
                if let Some(table) = &mut self.table {
                    table.cell.push_str(&t);
                } else {
                    self.spans.push(Span::styled(t.to_string(), self.style().patch(code())));
                }
            }
            Event::Html(t) | Event::InlineHtml(t) => {
                if self.table.is_none() && self.code.is_none() {
                    self.spans.push(Span::styled(t.trim_end().to_string(), dim()));
                }
            }
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.flush(),
            Event::Rule => {
                self.flush();
                self.blank();
                let _ = self.push_line(vec![Span::styled("─".repeat(self.width.min(80)), dim())]);
                self.lines.push(Line::default());
            }
            Event::TaskListMarker(done) => self.text(if done { "[x] " } else { "[ ] " }),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        let block = matches!(
            tag,
            Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::Item
                | Tag::CodeBlock(_)
                | Tag::Table(_)
                | Tag::BlockQuote(_)
        );
        self.start_tag(tag);
        if block {
            self.block_start = Some(self.pos);
        }
    }

    fn start_tag(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => {}
            Tag::Heading { level, .. } => {
                self.flush();
                self.blank();
                self.heading = Some(level);
                let style = match level {
                    HeadingLevel::H1 | HeadingLevel::H2 => accent().add_modifier(Modifier::BOLD),
                    _ => Style::new().add_modifier(Modifier::BOLD),
                };
                self.styles.push(style);
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quote += 1;
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                self.blank();
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.split([' ', ',']).next().unwrap_or("").to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::List(first) => {
                self.flush();
                if self.lists.is_empty() {
                    self.blank();
                }
                self.lists.push(first);
            }
            Tag::Item => {
                self.flush();
                let depth = self.lists.len().saturating_sub(1);
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}. ", *n - 1)
                    }
                    _ => ["• ", "◦ ", "▪ "][depth.min(2)].to_string(),
                };
                self.item_prefix = Some(format!("{}{marker}", "  ".repeat(depth)));
            }
            Tag::Emphasis => self.styles.push(Style::new().add_modifier(Modifier::ITALIC)),
            Tag::Strong => self.styles.push(Style::new().add_modifier(Modifier::BOLD)),
            Tag::Strikethrough => self.styles.push(Style::new().add_modifier(Modifier::CROSSED_OUT)),
            Tag::Link { dest_url, .. } => {
                self.styles.push(accent().add_modifier(Modifier::UNDERLINED));
                self.link_open = Some((self.chars(), dest_url.to_string()));
            }
            Tag::Table(_) => {
                self.flush();
                self.blank();
                self.table = Some(Table::default());
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(t) = &mut self.table {
                    t.rows.push(Vec::new());
                }
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                self.flush();
                if self.lists.is_empty() {
                    self.lines.push(Line::default());
                }
            }
            TagEnd::Heading(level) => {
                self.levels.push(level as u8);
                self.styles.pop();
                self.heading = None;
                let text: String = self.spans.iter().map(|s| s.content.as_ref()).collect();
                self.headings.push((text, self.lines.len()));
                self.flush();
                self.lines.push(Line::default());
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quote = self.quote.saturating_sub(1);
                self.blank();
            }
            TagEnd::CodeBlock => {
                if let Some((lang, buf)) = self.code.take() {
                    let gutter = dim();
                    let (header, copy) = block_header(&lang, self.width, false);
                    let _ = self.push_line(header.spans);
                    let line = self.lines.len() - 1;
                    for spans in highlight(&lang, &buf) {
                        let mut row = vec![Span::styled("│ ", gutter)];
                        row.extend(spans);
                        let _ = self.push_line(row);
                    }
                    let text = buf.trim_end_matches('\n').to_string();
                    self.blocks.push(Block { line, lang, text, copy });
                }
                self.lines.push(Line::default());
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                if self.lists.is_empty() {
                    self.blank();
                }
            }
            TagEnd::Item => self.flush(),
            TagEnd::Link => {
                self.styles.pop();
                if let Some((s, url)) = self.link_open.take() {
                    let e = self.chars();
                    if e > s && self.table.is_none() {
                        self.pending.push((s, e, url));
                    }
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.styles.pop();
            }
            TagEnd::TableHead => {
                if let Some(t) = &mut self.table {
                    t.header_rows = t.rows.len();
                }
            }
            TagEnd::TableCell => {
                if let Some(t) = &mut self.table {
                    let cell = std::mem::take(&mut t.cell).trim().to_string();
                    if let Some(row) = t.rows.last_mut() {
                        row.push(cell);
                    }
                }
            }
            TagEnd::Table => {
                if let Some(t) = self.table.take() {
                    for line in draw_table(&t, self.width) {
                        let _ = self.push_line(vec![line]);
                    }
                    self.lines.push(Line::default());
                }
            }
            _ => {}
        }
    }
}

fn fit(cell: &str, width: usize) -> String {
    let len = cell.chars().count();
    if len <= width {
        format!("{cell}{}", " ".repeat(width - len))
    } else {
        let cut: String = cell.chars().take(width.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

fn draw_table(t: &Table, width: usize) -> Vec<Span<'static>> {
    let cols = t.rows.iter().map(Vec::len).max().unwrap_or(0);
    if cols == 0 {
        return vec![];
    }
    let mut widths = vec![1usize; cols];
    for row in &t.rows {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(c.chars().count());
        }
    }
    while widths.iter().sum::<usize>() + 3 * cols + 1 > width {
        let (i, w) = widths.iter().enumerate().max_by_key(|(_, w)| **w).map(|(i, w)| (i, *w)).unwrap();
        if w <= 3 {
            break;
        }
        widths[i] = w - 1;
    }
    let border = |l: &str, m: &str, r: &str| {
        let parts: Vec<String> = widths.iter().map(|w| "─".repeat(w + 2)).collect();
        Span::styled(format!("{l}{}{r}", parts.join(m)), dim())
    };
    let mut out = vec![border("┌", "┬", "┐")];
    for (n, row) in t.rows.iter().enumerate() {
        let cells: Vec<String> =
            (0..cols).map(|i| fit(row.get(i).map(String::as_str).unwrap_or(""), widths[i])).collect();
        let style = if n < t.header_rows { Style::new().add_modifier(Modifier::BOLD) } else { Style::new() };
        out.push(Span::styled(format!("│ {} │", cells.join(" │ ")), style));
        if n + 1 == t.header_rows {
            out.push(border("├", "┼", "┤"));
        }
    }
    out.push(border("└", "┴", "┘"));
    out
}

fn assets() -> &'static (SyntaxSet, Theme) {
    static ASSETS: OnceLock<(SyntaxSet, Theme)> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let theme = two_face::theme::extra().get(two_face::theme::EmbeddedThemeName::Ansi).clone();
        (two_face::syntax::extra_newlines(), theme)
    })
}

fn color(c: syntect::highlighting::Color) -> Option<Color> {
    match c.a {
        0 => Some(Color::Indexed(c.r)),
        1 => None,
        _ => Some(Color::Rgb(c.r, c.g, c.b)),
    }
}

fn highlight(lang: &str, code: &str) -> Vec<Vec<Span<'static>>> {
    let (syntaxes, theme) = assets();
    let syntax = syntaxes.find_syntax_by_token(lang).unwrap_or_else(|| syntaxes.find_syntax_plain_text());
    let mut h = HighlightLines::new(syntax, theme);
    LinesWithEndings::from(code)
        .map(|line| {
            let line_text = line.replace('\t', "    ");
            match h.highlight_line(&line_text, syntaxes) {
                Ok(parts) => parts
                    .into_iter()
                    .map(|(st, t)| {
                        let mut style = Style::new();
                        if let Some(fg) = color(st.foreground) {
                            style = style.fg(fg);
                        }
                        Span::styled(t.trim_end_matches('\n').to_string(), style)
                    })
                    .collect(),
                Err(_) => vec![Span::raw(line_text.trim_end_matches('\n').to_string())],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(doc: &Doc) -> Vec<String> {
        doc.lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect()
    }

    #[test]
    fn tables_get_borders_and_aligned_columns() {
        let md = "| Name | Type |\n|---|---|\n| `push` | method |\n| len | fn |\n";
        let lines = text(&rendered(md, 80));
        let table: Vec<_> = lines.iter().filter(|l| !l.is_empty()).collect();
        assert_eq!(table[0], "┌──────┬────────┐");
        assert_eq!(table[1], "│ Name │ Type   │");
        assert_eq!(table[2], "├──────┼────────┤");
        assert_eq!(table[3], "│ push │ method │");
        assert_eq!(table[4], "│ len  │ fn     │");
        assert_eq!(table[5], "└──────┴────────┘");
    }

    #[test]
    fn wide_tables_shrink_to_the_width() {
        let md = "| a | b |\n|---|---|\n| aaaaaaaaaaaaaaaaaaaa | bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb |\n";
        let lines = text(&rendered(md, 30));
        assert!(lines.iter().all(|l| l.chars().count() <= 30), "{lines:#?}");
        assert!(lines.iter().any(|l| l.contains('…')), "{lines:#?}");
    }

    #[test]
    fn lists_get_bullets_and_numbers() {
        let lines = text(&rendered("- one\n- two\n  - inner\n\n1. first\n2. second\n", 80));
        assert!(lines.contains(&"• one".to_string()), "{lines:#?}");
        assert!(lines.contains(&"  ◦ inner".to_string()), "{lines:#?}");
        assert!(lines.contains(&"2. second".to_string()), "{lines:#?}");
    }

    #[test]
    fn code_blocks_keep_indentation_and_get_colors() {
        let doc = rendered("```ruby\ndef a\n  b = 1\nend\n```\n", 80);
        let lines = text(&doc);
        assert!(lines.iter().any(|l| l == "│   b = 1"), "{lines:#?}");
        assert!(lines.iter().any(|l| l.starts_with("╭ ruby ─")), "{lines:#?}");
        assert!(!lines.iter().any(|l| l.contains("```")), "{lines:#?}");
        let colored = doc.lines.iter().flat_map(|l| l.spans.iter()).filter(|s| s.style.fg.is_some()).count();
        assert!(colored >= 2, "{:#?}", doc.lines);
    }

    #[test]
    fn inline_markup_is_rendered() {
        let lines = text(&rendered("Use `Vec::push` and **bold** [link](https://x.y).\n", 80));
        assert_eq!(lines[0], "Use Vec::push and bold link.");
    }

    #[test]
    fn headings_are_recorded_with_their_line() {
        let doc = rendered("# Vec\n\ntext\n\n## push\n\nmore\n", 80);
        let names: Vec<_> = doc.headings.iter().map(|(h, _)| h.as_str()).collect();
        assert_eq!(names, ["Vec", "push"]);
        let (_, line) = &doc.headings[1];
        assert_eq!(text(&doc)[*line], "push");
    }

    #[test]
    fn offsets_map_source_positions_to_lines() {
        let md = "# A\n\nintro\n\nto_s ()\n\nReturns a string.\n";
        let doc = rendered(md, 80);
        let at = md.find("to_s").unwrap();
        assert_eq!(text(&doc)[line_for_offset(&doc, at)], "to_s ()");
        let raw_doc = raw(md);
        assert_eq!(text(&raw_doc)[line_for_offset(&raw_doc, at)], "to_s ()");
        assert_eq!(line_for_offset(&doc, 0), 0);
    }

    #[test]
    fn long_lines_wrap_to_the_width_at_spaces() {
        let doc = rendered("one two three four five six seven eight nine ten\n", 20);
        let lines = text(&doc);
        assert!(lines.iter().all(|l| l.chars().count() <= 20), "{lines:#?}");
        assert_eq!(lines[0], "one two three four");
        assert_eq!(lines[1], "five six seven eight");
    }

    #[test]
    fn wrapped_code_keeps_its_gutter() {
        let doc = rendered("```go\nfmt.Println(aaaaaaaaaa, bbbbbbbbbb, cccccccccc)\n```\n", 30);
        let lines = text(&doc);
        let body: Vec<_> = lines.iter().filter(|l| l.starts_with("│ ")).collect();
        assert!(body.len() >= 2, "{lines:#?}");
        assert!(lines.iter().all(|l| l.chars().count() <= 30), "{lines:#?}");
    }

    #[test]
    fn code_blocks_have_a_copy_button_and_keep_their_text() {
        let doc = rendered("text\n\n```ruby\ndef a\n  1\nend\n```\n", 40);
        assert_eq!(doc.blocks.len(), 1);
        let b = &doc.blocks[0];
        assert_eq!(b.text, "def a\n  1\nend");
        let header = &text(&doc)[b.line];
        assert!(header.starts_with("╭ ruby ─"), "{header}");
        assert!(header.ends_with("⧉ copy"), "{header}");
        assert_eq!(header.chars().count(), 40);
        assert_eq!(&header.chars().skip(b.copy.0).take(b.copy.1 - b.copy.0).collect::<String>(), "⧉ copy");
        let untitled = rendered("    plain code\n", 40);
        assert_eq!(untitled.blocks.len(), 1);
        assert!(text(&untitled)[untitled.blocks[0].line].starts_with("╭─"));
    }

    #[test]
    fn links_are_recorded_with_their_screen_position() {
        let doc = rendered(
            "See [Vec::push](vec#push) and [the docs](https://doc.rust-lang.org/) for more words here.\n",
            30,
        );
        let lines = text(&doc);
        let spots: Vec<_> = doc
            .links
            .iter()
            .map(|l| {
                (lines[l.line].chars().skip(l.start).take(l.end - l.start).collect::<String>(), l.url.clone())
            })
            .collect();
        assert_eq!(spots[0], ("Vec::push".to_string(), "vec#push".to_string()));
        let docs: Vec<_> =
            spots.iter().filter(|(_, u)| u.starts_with("https")).map(|(t, _)| t.as_str()).collect();
        assert_eq!(docs.concat().replace(' ', ""), "thedocs", "{spots:?}");
    }

    #[test]
    fn heading_lines_follow_wrapping() {
        let doc = rendered("aaaa bbbb cccc dddd eeee ffff gggg hhhh\n\n## push\n", 12);
        let (_, line) = &doc.headings[0];
        assert_eq!(text(&doc)[*line], "push");
    }

    #[test]
    fn raw_keeps_markdown() {
        let doc = raw("## push\n\n`x`\n");
        assert_eq!(text(&doc), ["## push", "", "`x`"]);
        assert_eq!(doc.headings, [("push".to_string(), 0)]);
    }
}
