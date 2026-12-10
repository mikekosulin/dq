use dq_app::App;
use dq_tui::{Arrangement, Focus, Screen, Settings, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

async fn book() -> (tempfile::TempDir, App) {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"Book","path":"book","type":"T"},{"name":"Bookmark","path":"book","type":"T"}],"types":[]}"#,
    )
    .unwrap();
    let body: String = (1..=5)
        .map(|c| {
            let paras: String = (0..20).map(|i| format!("<p>chapter {c} line {i}</p>")).collect();
            format!("<h2>Chapter {c}</h2>{paras}")
        })
        .collect();
    std::fs::write(
        src.path().join("db.json"),
        serde_json::json!({ "book": format!("<h1>Book</h1>{body}") }).to_string(),
    )
    .unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("lib", src.path()).await.unwrap();
    (data, app)
}

struct T {
    _data: tempfile::TempDir,
    app: App,
    ui: Ui,
    term: Terminal<TestBackend>,
    w: u16,
    h: u16,
}

async fn t(w: u16, h: u16) -> T {
    let (data, app) = book().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    T { _data: data, app, ui, term: Terminal::new(TestBackend::new(w, h)).unwrap(), w, h }
}

impl T {
    async fn key(&mut self, code: KeyCode) {
        self.ui.key(&self.app, KeyEvent::new(code, KeyModifiers::NONE)).await.unwrap();
    }

    async fn typed(&mut self, s: &str) {
        for c in s.chars() {
            self.key(KeyCode::Char(c)).await;
        }
    }

    fn screen(&mut self) -> Vec<String> {
        self.term.draw(|f| self.ui.draw(f)).unwrap();
        let buf = self.term.backend().buffer().clone();
        (0..self.h).map(|y| (0..self.w).map(|x| buf[(x, y)].symbol().to_string()).collect()).collect()
    }

    fn find(&mut self, text: &str) -> (u16, u16) {
        let screen = self.screen();
        for (y, line) in screen.iter().enumerate() {
            if let Some(i) = line.find(text) {
                return (line[..i].chars().count() as u16, y as u16);
            }
        }
        panic!("{text:?} not on screen:\n{}", screen.join("\n"));
    }

    async fn mouse(&mut self, kind: MouseEventKind, x: u16, y: u16) {
        let m = MouseEvent { kind, column: x, row: y, modifiers: KeyModifiers::NONE };
        self.ui.mouse(&self.app, m).await.unwrap();
    }

    async fn click(&mut self, text: &str) {
        let (x, y) = self.find(text);
        self.mouse(MouseEventKind::Down(MouseButton::Left), x + 1, y).await;
        self.mouse(MouseEventKind::Up(MouseButton::Left), x + 1, y).await;
    }

    fn row_of(&mut self, text: &str) -> u16 {
        self.find(text).1
    }
}

#[tokio::test]
async fn settings_tab_changes_values_by_click_and_keeps_them() {
    let mut t = t(120, 30).await;
    t.ui.key(&t.app, KeyEvent::new(KeyCode::Char('3'), KeyModifiers::ALT)).await.unwrap();
    assert_eq!(t.ui.screen, Screen::Settings);
    t.click("side by side").await;
    assert_eq!(t.ui.settings.layout, Arrangement::Stacked, "a click on the value goes to the next one");
    t.key(KeyCode::Down).await;
    t.key(KeyCode::Right).await;
    assert_eq!(t.ui.settings.split, 40);
    t.click("Outline panel").await;
    assert!(!t.ui.settings.outline, "a click on a check row toggles it");
    assert!(t.screen().join("\n").contains("[ ] off"));
    assert!(t.screen().join("\n").contains("A list of the headings"), "the selected row is explained");
    let saved = Settings::load(t._data.path());
    assert_eq!((saved.layout, saved.split, saved.outline), (Arrangement::Stacked, 40, false));
    t.click("¹search").await;
    assert_eq!(t.ui.screen, Screen::Search);
}

#[tokio::test]
async fn stacked_and_page_only_layouts() {
    let mut t = t(120, 40).await;
    t.typed("Book").await;
    t.ui.settings.layout = Arrangement::Stacked;
    let results = t.row_of("┐results┌");
    let page = t.row_of("┐Book┌");
    assert!(results < page, "results above the page");

    t.ui.settings.layout = Arrangement::Page;
    let s = t.screen().join("\n");
    assert!(s.contains("┐results┌") && !s.contains("chapter 1 line 0"), "search shows only results:\n{s}");
    t.key(KeyCode::Enter).await;
    let s = t.screen().join("\n");
    assert!(!s.contains("┐results┌") && s.contains("chapter 1 line 0"), "reader shows only the page:\n{s}");
    t.key(KeyCode::Char('v')).await;
    assert_eq!(t.ui.settings.layout, Arrangement::Side);
}

#[tokio::test]
async fn the_results_panel_resizes_with_keys_and_by_dragging_the_border() {
    let mut t = t(120, 30).await;
    t.typed("Book").await;
    t.key(KeyCode::Enter).await;
    t.key(KeyCode::Char('+')).await;
    assert_eq!(t.ui.settings.split, 40);
    t.key(KeyCode::Char('-')).await;
    t.key(KeyCode::Char('-')).await;
    assert_eq!(t.ui.settings.split, 30);
    t.screen();
    let border_x = 36;
    t.mouse(MouseEventKind::Down(MouseButton::Left), border_x, 10).await;
    t.mouse(MouseEventKind::Drag(MouseButton::Left), 60, 10).await;
    t.mouse(MouseEventKind::Up(MouseButton::Left), 60, 10).await;
    assert_eq!(t.ui.settings.split, 50);
}

#[tokio::test]
async fn the_outline_lists_sections_and_a_click_jumps_there() {
    let mut t = t(160, 30).await;
    t.typed("Book").await;
    let s = t.screen().join("\n");
    assert!(s.contains("┐outline┌") && s.contains("Chapter 5"), "{s}");
    let screen = t.screen();
    let y = screen.iter().position(|l| l.chars().skip(128).collect::<String>().contains("Chapter 4")).unwrap()
        as u16;
    let x = 135;
    t.mouse(MouseEventKind::Down(MouseButton::Left), x + 1, y).await;
    assert_eq!(t.ui.focus, Focus::Page);
    assert!(t.screen()[0..].iter().any(|l| l.contains("› Chapter 4")), "title shows the section");
    t.key(KeyCode::Char('o')).await;
    assert!(!t.screen().join("\n").contains("┐outline┌"));
}

#[tokio::test]
async fn clicks_on_results_hints_notice_and_scrollbar() {
    let mut t = t(120, 30).await;
    t.typed("Book").await;
    assert!(t.ui.items.len() >= 2);
    let row = t.row_of("Bookmark");
    t.mouse(MouseEventKind::Down(MouseButton::Left), 5, row).await;
    assert_eq!(t.ui.selected, 1);
    assert_eq!(t.ui.focus, Focus::Results);
    t.mouse(MouseEventKind::Down(MouseButton::Left), 5, row).await;
    assert_eq!(t.ui.focus, Focus::Page, "a second click opens the reader");

    t.click("Esc search").await;
    assert_eq!(t.ui.focus, Focus::Results, "footer hints are buttons");

    t.ui.notice = Some("hello".into());
    t.click("hello").await;
    assert_eq!(t.ui.notice, None);

    let before = t.screen().join("\n");
    let bar_x = t.w - 1;
    t.mouse(MouseEventKind::Down(MouseButton::Left), bar_x, t.h - 4).await;
    let after = t.screen().join("\n");
    assert_ne!(before, after);
    assert!(after.contains("chapter 5"), "{after}");
}

#[tokio::test]
async fn details_add_a_text_preview_to_results() {
    let mut t = t(120, 30).await;
    t.typed("Chapter").await;
    assert!(!t.screen().join("\n").contains("line 0 chapter"));
    t.ui.settings.details = true;
    let s = t.screen().join("\n");
    assert!(s.contains("line 0 chapter") && !s.contains("## Chapter"), "{s}");
}
