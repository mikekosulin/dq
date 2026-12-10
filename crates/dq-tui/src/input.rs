use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::text::Span;

#[derive(Debug, Default, Clone)]
pub struct Input {
    text: String,
    cursor: usize,
}

fn width(s: &str) -> usize {
    Span::raw(s).width()
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Input {
    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    pub fn insert(&mut self, s: &str) {
        let clean: String =
            s.replace("\r\n", " ").chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        self.text.insert_str(self.cursor, &clean);
        self.cursor += clean.len();
    }

    fn prev(&self, at: usize) -> usize {
        self.text[..at].char_indices().next_back().map_or(0, |(i, _)| i)
    }

    fn next(&self, at: usize) -> usize {
        self.text[at..].chars().next().map_or(at, |c| at + c.len_utf8())
    }

    fn word_left(&self) -> usize {
        let mut at = self.cursor;
        while at > 0 && !self.text[self.prev(at)..].starts_with(is_word) {
            at = self.prev(at);
        }
        while at > 0 && self.text[self.prev(at)..].starts_with(is_word) {
            at = self.prev(at);
        }
        at
    }

    fn word_right(&self) -> usize {
        let mut at = self.cursor;
        while at < self.text.len() && !self.text[at..].starts_with(is_word) {
            at = self.next(at);
        }
        while at < self.text.len() && self.text[at..].starts_with(is_word) {
            at = self.next(at);
        }
        at
    }

    fn cut(&mut self, from: usize, to: usize) -> bool {
        let (from, to) = (from.min(to), from.max(to));
        self.text.replace_range(from..to, "");
        self.cursor = from;
        from != to
    }

    fn go(&mut self, to: usize) -> bool {
        self.cursor = to;
        false
    }

    pub fn key(&mut self, key: KeyEvent) -> Option<bool> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let at = self.cursor;
        Some(match key.code {
            KeyCode::Char(c) if !ctrl && !alt => {
                self.insert(c.encode_utf8(&mut [0; 4]));
                true
            }
            KeyCode::Left if ctrl || alt => self.go(self.word_left()),
            KeyCode::Right if ctrl || alt => self.go(self.word_right()),
            KeyCode::Left => self.go(self.prev(at)),
            KeyCode::Right => self.go(self.next(at)),
            KeyCode::Home => self.go(0),
            KeyCode::End => self.go(self.text.len()),
            KeyCode::Backspace if ctrl || alt => self.cut(self.word_left(), at),
            KeyCode::Backspace => self.cut(self.prev(at), at),
            KeyCode::Delete => self.cut(at, self.next(at)),
            KeyCode::Char('b') if alt => self.go(self.word_left()),
            KeyCode::Char('f') if alt => self.go(self.word_right()),
            KeyCode::Char('d') if alt => self.cut(at, self.word_right()),
            KeyCode::Char('a') if ctrl => self.go(0),
            KeyCode::Char('e') if ctrl => self.go(self.text.len()),
            KeyCode::Char('b') if ctrl => self.go(self.prev(at)),
            KeyCode::Char('f') if ctrl => self.go(self.next(at)),
            KeyCode::Char('h') if ctrl => self.cut(self.prev(at), at),
            KeyCode::Char('w') if ctrl => self.cut(self.word_left(), at),
            KeyCode::Char('u') if ctrl => self.cut(0, at),
            KeyCode::Char('k') if ctrl => self.cut(at, self.text.len()),
            _ => return None,
        })
    }

    pub fn view(&self, cols: usize) -> (String, usize) {
        let before = &self.text[..self.cursor];
        let mut start = 0;
        while start < before.len() && width(&before[start..]) >= cols.max(1) {
            start = self.next(start);
        }
        let col = width(&before[start..]);
        let mut shown = String::new();
        for c in self.text[start..].chars() {
            shown.push(c);
            if width(&shown) > cols.saturating_sub(1) {
                shown.pop();
                break;
            }
        }
        (shown, col)
    }
}
