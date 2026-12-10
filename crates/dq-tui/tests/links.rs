use dq_app::App;
use dq_tui::{Focus, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::sync::{Arc, Mutex};

async fn docs() -> (tempfile::TempDir, App) {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"Alpha","path":"guide/a","type":"T"}],"types":[]}"#,
    )
    .unwrap();
    let a = r#"<h1>Alpha</h1><p>See <a href="b#part">part of B</a> or <a href="https://example.com/">the site</a>.</p><pre data-language="go">fmt.Println(1)
fmt.Println(2)</pre>"#;
    let filler: String = (0..30).map(|i| format!("<p>filler {i}</p>")).collect();
    let b = format!(r#"<h1>Beta</h1>{filler}<h2 id="part">The part</h2><p>Here it is.</p>"#);
    std::fs::write(src.path().join("db.json"), serde_json::json!({ "guide/a": a, "guide/b": b }).to_string())
        .unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("lib", src.path()).await.unwrap();
    (data, app)
}

struct T {
    _d: tempfile::TempDir,
    app: App,
    ui: Ui,
    term: Terminal<TestBackend>,
    copied: Arc<Mutex<Vec<String>>>,
    opened: Arc<Mutex<Vec<String>>>,
}

async fn t() -> T {
    let (d, app) = docs().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    let copied = Arc::new(Mutex::new(Vec::new()));
    let c = copied.clone();
    ui.clipboard = Arc::new(move |s: &str| {
        c.lock().unwrap().push(s.to_string());
        Ok(())
    });
    let opened = Arc::new(Mutex::new(Vec::new()));
    let o = opened.clone();
    ui.opener = Arc::new(move |s: &str| {
        o.lock().unwrap().push(s.to_string());
        Ok(())
    });
    for c in "Alpha".chars() {
        ui.key(&app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)).await.unwrap();
    }
    T { _d: d, app, ui, term: Terminal::new(TestBackend::new(110, 24)).unwrap(), copied, opened }
}

impl T {
    fn screen(&mut self) -> Vec<String> {
        self.term.draw(|f| self.ui.draw(f)).unwrap();
        let buf = self.term.backend().buffer().clone();
        (0..24).map(|y| (0..110).map(|x| buf[(x, y)].symbol().to_string()).collect()).collect()
    }

    async fn click(&mut self, text: &str) {
        let s = self.screen();
        let (y, line) = s
            .iter()
            .enumerate()
            .find(|(_, l)| l.contains(text))
            .unwrap_or_else(|| panic!("{text}:\n{}", s.join("\n")));
        let x = line[..line.find(text).unwrap()].chars().count() as u16 + 1;
        let m = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        };
        self.ui.mouse(&self.app, m).await.unwrap();
    }

    async fn key(&mut self, code: KeyCode) {
        self.ui.key(&self.app, KeyEvent::new(code, KeyModifiers::NONE)).await.unwrap();
    }

    fn title(&self) -> String {
        self.ui.page.as_ref().unwrap().title.clone()
    }
}

#[tokio::test]
async fn code_blocks_copy_by_click_or_y() {
    let mut t = t().await;
    let s = t.screen().join("\n");
    assert!(s.contains("╭ go ─") && s.contains("⧉ copy"), "{s}");
    t.click("⧉ copy").await;
    assert_eq!(*t.copied.lock().unwrap(), ["fmt.Println(1)\nfmt.Println(2)"]);
    let s = t.screen().join("\n");
    assert!(s.contains("✓ copied") && s.contains("Copied 2 lines"), "{s}");

    t.key(KeyCode::Enter).await;
    t.key(KeyCode::Char('y')).await;
    assert_eq!(t.copied.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_click_on_a_link_opens_the_target_section_and_back_returns() {
    let mut t = t().await;
    t.click("part of B").await;
    assert_eq!(t.title(), "Beta");
    assert_eq!(t.ui.focus, Focus::Page);
    let s = t.screen().join("\n");
    assert!(s.contains("The part") && !s.contains("filler 0 "), "opens at the anchor:\n{s}");
    t.key(KeyCode::Char('H')).await;
    assert_eq!(t.title(), "Alpha");
}

#[tokio::test]
async fn f_selects_links_and_enter_follows() {
    let mut t = t().await;
    t.key(KeyCode::Enter).await;
    t.screen();
    t.key(KeyCode::Char('f')).await;
    assert_eq!(t.ui.link, Some(0));
    t.key(KeyCode::Char('f')).await;
    assert_eq!(t.ui.link, Some(1));
    t.key(KeyCode::Enter).await;
    assert_eq!(*t.opened.lock().unwrap(), ["https://example.com/"]);
    assert_eq!(t.title(), "Alpha", "external links do not change the page");
    t.screen();
    t.key(KeyCode::Char('F')).await;
    t.key(KeyCode::Char('F')).await;
    assert_eq!(t.ui.link, Some(0));
    t.key(KeyCode::Enter).await;
    assert_eq!(t.title(), "Beta");
}

#[test]
fn relative_links_resolve_against_the_page() {
    use dq_tui::resolve;
    assert_eq!(resolve("guide/a", "b#part"), "guide/b#part");
    assert_eq!(resolve("guide/a", "../ref/x"), "ref/x");
    assert_eq!(resolve("guide/a#top", "#other"), "guide/a#other");
    assert_eq!(resolve("guide/a", "/root/y"), "root/y");
}
