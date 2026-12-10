use dq_app::App;
use dq_tui::{Focus, Item, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

async fn app() -> (tempfile::TempDir, App) {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &dq_testkit::demo_dir()).await.unwrap();
    (data, app)
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

async fn type_text(ui: &mut Ui, app: &App, text: &str) {
    for c in text.chars() {
        assert!(!ui.key(app, key(KeyCode::Char(c))).await.unwrap());
    }
}

fn screen(ui: &Ui, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| ui.draw(f)).unwrap();
    let buf = terminal.backend().buffer().clone();
    (0..h)
        .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[tokio::test]
async fn typing_searches_live_and_opens_the_first_result() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "push").await;
    assert_eq!(ui.query(), "push");
    assert!(matches!(&ui.items[0], Item::Symbol(e) if e.name == "Vec::push"));
    assert_eq!(ui.page.as_ref().unwrap().title, "Vec");
    assert_eq!(ui.anchor, "push");
    assert_eq!(ui.scroll, 0);
}

#[tokio::test]
async fn arrows_move_the_selection_and_load_its_page() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "started").await;
    assert_eq!(ui.page.as_ref().unwrap().title, "Getting started");
    for _ in 0..7 {
        ui.key(&app, key(KeyCode::Backspace)).await.unwrap();
    }
    type_text(&mut ui, &app, "pop").await;
    assert!(ui.items.len() >= 2, "{:?}", ui.items);
    assert_eq!(ui.selected, 0);
    ui.key(&app, key(KeyCode::Down)).await.unwrap();
    assert_eq!(ui.selected, 1);
    assert_eq!(ui.page.as_ref().unwrap().title, "Vec");
    ui.key(&app, key(KeyCode::Up)).await.unwrap();
    ui.key(&app, key(KeyCode::Up)).await.unwrap();
    assert_eq!(ui.selected, 0);
}

#[tokio::test]
async fn tab_moves_focus_to_the_page_and_arrows_scroll_it() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "Vec").await;
    let before = ui.scroll;
    ui.key(&app, key(KeyCode::Tab)).await.unwrap();
    assert_eq!(ui.focus, Focus::Page);
    ui.key(&app, key(KeyCode::Down)).await.unwrap();
    assert_eq!(ui.scroll, before + 1);
    ui.key(&app, key(KeyCode::Tab)).await.unwrap();
    assert_eq!(ui.focus, Focus::Results);
}

#[tokio::test]
async fn esc_leaves_the_input_then_digits_switch_tabs_and_ctrl_c_quits() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "push").await;
    assert!(!ui.key(&app, key(KeyCode::Esc)).await.unwrap());
    assert_eq!(ui.query(), "push", "Esc keeps the query");
    assert!(ui.normal);
    ui.key(&app, key(KeyCode::Char('2'))).await.unwrap();
    assert_eq!(ui.screen, dq_tui::Screen::Docsets, "digits switch tabs outside the input");
    ui.key(&app, key(KeyCode::Char('1'))).await.unwrap();
    ui.key(&app, key(KeyCode::Char('x'))).await.unwrap();
    assert_eq!(ui.query(), "pushx", "a letter returns to typing");
    ui.key(&app, key(KeyCode::Esc)).await.unwrap();
    ui.key(&app, key(KeyCode::Char('c'))).await.unwrap();
    assert_eq!(ui.query(), "");
    assert!(!ui.normal);
    ui.key(&app, key(KeyCode::Esc)).await.unwrap();
    assert!(!ui.key(&app, key(KeyCode::Esc)).await.unwrap(), "Esc never quits");
    assert_eq!(ui.menu, Some(0), "the second Esc opens the menu");
    let mut ui = Ui::new();
    assert!(ui.key(&app, KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)).await.unwrap());
}

#[tokio::test]
async fn screen_shows_query_results_and_page() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "demo:push").await;
    let s = screen(&ui, 110, 24);
    assert!(s.contains("demo:push"), "{s}");
    assert!(s.contains("Vec::push"), "{s}");
    assert!(s.contains("Appends an element"), "{s}");
}

#[tokio::test]
async fn empty_screen_explains_how_to_start() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    let s = screen(&ui, 110, 24);
    assert!(s.contains("Type to search"), "{s}");
    assert!(s.contains("Ctrl+O"), "{s}");

    let ui = Ui::new();
    let s = screen(&ui, 110, 24);
    assert!(s.contains("No docsets yet"), "{s}");
}

#[tokio::test]
async fn page_opens_at_the_selected_section() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "Vec::pop").await;
    let s = screen(&ui, 110, 14);
    let first_page_line = s.lines().nth(6).unwrap();
    assert!(first_page_line.contains("pop"), "{s}");
}

#[tokio::test]
async fn ctrl_r_switches_between_rendered_and_markdown() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "Vec").await;
    let rendered = screen(&ui, 110, 24);
    assert!(!rendered.contains("## push"), "{rendered}");
    assert!(!ui.key(&app, KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)).await.unwrap());
    assert!(ui.raw);
    assert_eq!(ui.query(), "Vec");
    let raw = screen(&ui, 110, 24);
    assert!(raw.contains("## push"), "{raw}");
    assert!(raw.contains("markdown"), "{raw}");
}

#[tokio::test]
async fn symbol_opens_at_its_element_id_even_without_a_heading() {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"URI::MailTo#to_s","path":"mailto#method-i-to_s","type":"URI"}],"types":[]}"#,
    )
    .unwrap();
    let filler: String = (0..40).map(|i| format!("<p>filler paragraph {i}</p>")).collect();
    let db = format!(
        r#"{{"mailto":"<h1>class URI::MailTo</h1>{filler}<div class=\"method-heading\" id=\"method-i-to_s\"><span>to_s</span> ()</div><p>Returns the mailto string.</p>"}}"#
    );
    std::fs::write(src.path().join("db.json"), db).unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("ruby", src.path()).await.unwrap();

    let mut ui = Ui::new();
    type_text(&mut ui, &app, "MailTo#to_s").await;
    let s = screen(&ui, 110, 16);
    assert!(s.contains("to_s ()"), "{s}");
    assert!(!s.contains("filler paragraph 0\n"), "{s}");
}

#[tokio::test]
async fn notice_is_shown_in_the_status_line() {
    let mut ui = Ui::new();
    ui.notice = Some("ruby~4.0 uses an old data format. Run: dq update".into());
    let s = screen(&ui, 110, 12);
    assert!(s.contains("Run: dq update"), "{s}");
}

#[tokio::test]
async fn a_short_page_does_not_scroll() {
    let (_d, app) = app().await;
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "started").await;
    let before = screen(&ui, 110, 24);
    ui.key(&app, key(KeyCode::Tab)).await.unwrap();
    for _ in 0..3 {
        ui.key(&app, key(KeyCode::Down)).await.unwrap();
    }
    ui.key(&app, key(KeyCode::PageDown)).await.unwrap();
    let after = screen(&ui, 110, 24);
    let page = |s: &str| {
        s.lines().skip(6).take(17).map(|l| l.chars().skip(40).collect::<String>()).collect::<Vec<_>>()
    };
    assert_eq!(page(&before), page(&after));
}

#[tokio::test]
async fn sections_stay_visible_when_many_symbols_match() {
    let src = tempfile::tempdir().unwrap();
    let entries: Vec<String> =
        (0..40).map(|i| format!(r#"{{"name":"push{i}","path":"p","type":"T"}}"#)).collect();
    std::fs::write(
        src.path().join("index.json"),
        format!(r#"{{"entries":[{}],"types":[]}}"#, entries.join(",")),
    )
    .unwrap();
    std::fs::write(src.path().join("db.json"), r#"{"p":"<h1>P</h1><h2>push</h2><p>push it</p>"}"#).unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("x", src.path()).await.unwrap();
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "push").await;
    let symbols = ui.items.iter().filter(|i| matches!(i, Item::Symbol(_))).count();
    let sections = ui.items.iter().filter(|i| matches!(i, Item::Section(_))).count();
    assert!(symbols <= 12, "{symbols}");
    assert!(sections >= 1);
}

#[tokio::test]
async fn at_most_two_sections_per_page() {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(src.path().join("index.json"), r#"{"entries":[],"types":[]}"#).unwrap();
    let body: String = (0..6).map(|i| format!("<h2>Methods {i}</h2><p>lock the mutex {i}</p>")).collect();
    std::fs::write(
        src.path().join("db.json"),
        format!(r#"{{"p":"<h1>P</h1>{body}","q":"<h1>Q</h1><p>mutex here</p>"}}"#),
    )
    .unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("x", src.path()).await.unwrap();
    let mut ui = Ui::new();
    type_text(&mut ui, &app, "mutex").await;
    let from_p = ui.items.iter().filter(|i| matches!(i, Item::Section(h) if h.path == "p")).count();
    assert_eq!(from_p, 2, "{:?}", ui.items);
    assert!(ui.items.iter().any(|i| matches!(i, Item::Section(h) if h.path == "q")));
}

#[tokio::test]
async fn search_box_shows_when_semantic_search_is_on() {
    let mut ui = Ui::new();
    assert!(!screen(&ui, 110, 12).contains("semantic"));
    ui.semantic = true;
    assert!(screen(&ui, 110, 12).lines().next().unwrap().contains("semantic"));
}
