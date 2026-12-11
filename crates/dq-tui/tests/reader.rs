use dq_app::App;
use dq_tui::{Focus, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};

async fn long_page() -> (tempfile::TempDir, App) {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"Book","path":"book","type":"T"}],"types":[]}"#,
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
    std::mem::forget(src);
    (data, app)
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

struct Screen {
    terminal: Terminal<TestBackend>,
}

impl Screen {
    fn new() -> Self {
        Self { terminal: Terminal::new(TestBackend::new(100, 24)).unwrap() }
    }

    fn draw(&mut self, ui: &Ui) -> String {
        self.terminal.draw(|f| ui.draw(f)).unwrap();
        let buf = self.terminal.backend().buffer().clone();
        (0..24)
            .map(|y| (0..100).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn first_page_line(&mut self, ui: &Ui) -> String {
        let s = self.draw(ui);
        s.lines()
            .nth(6)
            .unwrap()
            .chars()
            .skip(36)
            .collect::<String>()
            .trim()
            .trim_matches('│')
            .trim()
            .to_string()
    }
}

async fn open_book(ui: &mut Ui, app: &App) {
    for c in "Book".chars() {
        ui.key(app, key(KeyCode::Char(c))).await.unwrap();
    }
}

#[tokio::test]
async fn the_page_scrolls_while_typing() {
    let (_d, app) = long_page().await;
    let mut ui = Ui::new();
    let mut s = Screen::new();
    open_book(&mut ui, &app).await;
    let first = s.first_page_line(&ui);
    ui.key(&app, ctrl('d')).await.unwrap();
    assert_ne!(s.first_page_line(&ui), first);
    assert_eq!(ui.query(), "Book");
    assert_eq!(ui.focus, Focus::Results);
    ui.key(&app, ctrl('u')).await.unwrap();
    assert_eq!(s.first_page_line(&ui), first);
    ui.key(&app, KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)).await.unwrap();
    assert_ne!(s.first_page_line(&ui), first);
}

#[tokio::test]
async fn reader_mode_uses_single_keys() {
    let (_d, app) = long_page().await;
    let mut ui = Ui::new();
    let mut s = Screen::new();
    open_book(&mut ui, &app).await;
    s.draw(&ui);
    ui.key(&app, key(KeyCode::Enter)).await.unwrap();
    assert_eq!(ui.focus, Focus::Page);

    ui.key(&app, key(KeyCode::Char('G'))).await.unwrap();
    let screen = s.draw(&ui);
    assert!(screen.contains("chapter 5 line 19"), "{screen}");
    assert!(screen.contains("┐end┌"), "{screen}");

    ui.key(&app, key(KeyCode::Char('g'))).await.unwrap();
    ui.key(&app, key(KeyCode::Char(']'))).await.unwrap();
    ui.key(&app, key(KeyCode::Char(']'))).await.unwrap();
    assert!(s.first_page_line(&ui).contains("Chapter 2"), "{}", s.draw(&ui));
    ui.key(&app, key(KeyCode::Char('['))).await.unwrap();
    assert!(s.first_page_line(&ui).contains("Chapter 1"));

    let before = s.first_page_line(&ui);
    ui.key(&app, key(KeyCode::Char(' '))).await.unwrap();
    let after = s.first_page_line(&ui);
    assert_ne!(before, after);
    ui.key(&app, key(KeyCode::Char('b'))).await.unwrap();
    assert_eq!(s.first_page_line(&ui), before);

    ui.key(&app, key(KeyCode::Char('j'))).await.unwrap();
    assert_eq!(ui.query(), "Book", "letters do not go to the query in reader mode");
    ui.key(&app, key(KeyCode::Esc)).await.unwrap();
    assert_eq!(ui.focus, Focus::Results);
    assert!(ui.key(&app, key(KeyCode::Enter)).await.is_ok());
    assert!(ui.key(&app, key(KeyCode::Char('q'))).await.unwrap(), "q quits in reader mode");
}

#[tokio::test]
async fn the_page_shows_position_and_current_section() {
    let (_d, app) = long_page().await;
    let mut ui = Ui::new();
    let mut s = Screen::new();
    open_book(&mut ui, &app).await;
    assert!(s.draw(&ui).lines().nth(5).unwrap().contains("0%"));
    ui.key(&app, key(KeyCode::Enter)).await.unwrap();
    for _ in 0..3 {
        ui.key(&app, key(KeyCode::Char(']'))).await.unwrap();
    }
    let top = s.draw(&ui).lines().nth(5).unwrap().to_string();
    assert!(top.contains("› Chapter 3"), "{top}");
    assert!(top.contains('%'), "{top}");
}

#[tokio::test]
async fn mouse_wheel_scrolls_the_page_under_the_pointer() {
    let (_d, app) = long_page().await;
    let mut ui = Ui::new();
    let mut s = Screen::new();
    open_book(&mut ui, &app).await;
    let first = s.first_page_line(&ui);
    let wheel = |kind, column| MouseEvent { kind, column, row: 10, modifiers: KeyModifiers::NONE };
    ui.mouse(&app, wheel(MouseEventKind::ScrollDown, 70)).await.unwrap();
    assert_ne!(s.first_page_line(&ui), first);
    ui.mouse(&app, wheel(MouseEventKind::ScrollUp, 70)).await.unwrap();
    assert_eq!(s.first_page_line(&ui), first);
}

#[tokio::test]
async fn the_cursor_is_in_the_search_box_and_moves_with_arrows() {
    let (_d, app) = long_page().await;
    let mut ui = Ui::new();
    let mut s = Screen::new();
    open_book(&mut ui, &app).await;
    s.draw(&ui);
    let end = s.terminal.get_cursor_position().unwrap();
    ui.key(&app, key(KeyCode::Left)).await.unwrap();
    ui.key(&app, key(KeyCode::Left)).await.unwrap();
    s.draw(&ui);
    let pos = s.terminal.get_cursor_position().unwrap();
    assert_eq!((pos.x + 2, pos.y), (end.x, end.y));
    ui.key(&app, key(KeyCode::Char('X'))).await.unwrap();
    assert_eq!(ui.query(), "BoXok");
}

#[tokio::test]
async fn f1_shows_all_keys_and_any_key_closes_it() {
    let (_d, app) = long_page().await;
    let mut ui = Ui::new();
    let mut s = Screen::new();
    ui.key(&app, key(KeyCode::F(1))).await.unwrap();
    let screen = s.draw(&ui);
    assert!(screen.contains("Reader") && screen.contains("next / previous heading"), "{screen}");
    ui.key(&app, key(KeyCode::Char('x'))).await.unwrap();
    assert!(!s.draw(&ui).contains("next / previous heading"));
    assert_eq!(ui.query(), "", "the closing key is not typed");
    ui.key(&app, key(KeyCode::Char('?'))).await.unwrap();
    assert!(ui.help, "? opens help when the query is empty");
    ui.key(&app, key(KeyCode::Esc)).await.unwrap();
    open_book(&mut ui, &app).await;
    ui.key(&app, key(KeyCode::Char('?'))).await.unwrap();
    assert!(!ui.help);
    assert_eq!(ui.query(), "Book?");
}

#[tokio::test]
async fn a_section_without_its_own_anchor_opens_at_its_heading() {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"Book","path":"book","type":"T"}],"types":[]}"#,
    )
    .unwrap();
    let filler: String = (0..40).map(|i| format!("<p>filler line {i}</p>")).collect();
    let html =
        format!("<h1>Book</h1><h2 id=\"top\">Top</h2>{filler}<h3>Deep</h3><p>zebrafish words</p>{filler}");
    std::fs::write(src.path().join("db.json"), serde_json::json!({ "book": html }).to_string()).unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("lib", src.path()).await.unwrap();

    let mut ui = Ui::new();
    let mut s = Screen::new();
    for c in "zebrafish".chars() {
        ui.key(&app, key(KeyCode::Char(c))).await.unwrap();
    }
    let line = s.first_page_line(&ui);
    assert!(line.contains("Deep"), "{line}\n{}", s.draw(&ui));
}
