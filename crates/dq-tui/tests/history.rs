use dq_app::App;
use dq_tui::{Focus, Item, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

async fn books() -> (tempfile::TempDir, App) {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"Alpha","path":"alpha","type":"T"},{"name":"Beta","path":"beta","type":"T"}],"types":[]}"#,
    )
    .unwrap();
    let page = |name: &str| {
        let body: String = (0..60).map(|i| format!("<p>{name} line {i}</p>")).collect();
        format!("<h1>{name}</h1>{body}")
    };
    std::fs::write(
        src.path().join("db.json"),
        serde_json::json!({ "alpha": page("Alpha"), "beta": page("Beta") }).to_string(),
    )
    .unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("lib", src.path()).await.unwrap();
    (data, app)
}

fn key(c: KeyCode) -> KeyEvent {
    KeyEvent::new(c, KeyModifiers::NONE)
}

async fn press(ui: &mut Ui, app: &App, codes: &[KeyCode]) {
    for c in codes {
        ui.key(app, key(*c)).await.unwrap();
    }
}

async fn typed(ui: &mut Ui, app: &App, s: &str) {
    for c in s.chars() {
        ui.key(app, key(KeyCode::Char(c))).await.unwrap();
    }
}

fn draw(ui: &Ui) -> String {
    let mut t = Terminal::new(TestBackend::new(110, 24)).unwrap();
    t.draw(|f| ui.draw(f)).unwrap();
    let buf = t.backend().buffer().clone();
    (0..24)
        .map(|y| (0..110).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

async fn read(ui: &mut Ui, app: &App, name: &str) {
    press(ui, app, &[KeyCode::Esc, KeyCode::Char('c')]).await;
    typed(ui, app, name).await;
    press(ui, app, &[KeyCode::Enter]).await;
    draw(ui);
}

#[tokio::test]
async fn back_and_forward_restore_pages_and_positions() {
    let (_d, app) = books().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    read(&mut ui, &app, "Alpha").await;
    press(&mut ui, &app, &[KeyCode::Char('d')]).await;
    let alpha_scroll = ui.scroll;
    assert!(alpha_scroll > 0);
    read(&mut ui, &app, "Beta").await;
    assert_eq!(ui.page.as_ref().unwrap().title, "Beta");

    press(&mut ui, &app, &[KeyCode::Char('H')]).await;
    assert_eq!(ui.page.as_ref().unwrap().title, "Alpha");
    assert_eq!(ui.scroll, alpha_scroll, "back restores the position");
    assert_eq!(ui.focus, Focus::Page);
    press(&mut ui, &app, &[KeyCode::Char('L')]).await;
    assert_eq!(ui.page.as_ref().unwrap().title, "Beta");
    press(&mut ui, &app, &[KeyCode::Char('L')]).await;
    assert!(ui.notice.as_deref().unwrap().contains("No later page"));
    ui.key(&app, KeyEvent::new(KeyCode::Left, KeyModifiers::ALT)).await.unwrap();
    assert_eq!(ui.page.as_ref().unwrap().title, "Alpha");
}

#[tokio::test]
async fn an_empty_query_lists_recent_pages_and_they_survive_a_restart() {
    let (_d, app) = books().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    assert!(ui.items.is_empty());
    read(&mut ui, &app, "Alpha").await;
    read(&mut ui, &app, "Beta").await;
    press(&mut ui, &app, &[KeyCode::Esc, KeyCode::Char('c')]).await;
    let titles: Vec<_> =
        ui.items.iter().map(|i| if let Item::Recent(v) = i { v.title.clone() } else { "?".into() }).collect();
    assert_eq!(titles, ["Beta", "Alpha"]);
    assert!(draw(&ui).contains("recent┌─┐2"));

    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    assert_eq!(ui.items.len(), 2);
    press(&mut ui, &app, &[KeyCode::Down, KeyCode::Enter]).await;
    assert_eq!(ui.page.as_ref().unwrap().title, "Alpha");
    assert_eq!(ui.focus, Focus::Page);
}

#[tokio::test]
async fn find_in_page_highlights_and_steps_through_matches() {
    let (_d, app) = books().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    read(&mut ui, &app, "Alpha").await;
    press(&mut ui, &app, &[KeyCode::Char('/')]).await;
    typed(&mut ui, &app, "line 5").await;
    assert_eq!(ui.query(), "Alpha", "find text does not go to the search box");
    assert_eq!(ui.find.hits.len(), 11, "line 5 and line 50..59");
    let s = draw(&ui);
    assert!(s.contains("1/11"), "{s}");
    assert!(s.contains("Alpha line 5"), "{s}");
    press(&mut ui, &app, &[KeyCode::Enter, KeyCode::Char('n'), KeyCode::Char('n')]).await;
    let s = draw(&ui);
    assert!(s.contains("3/11") && s.contains("Alpha line 51"), "{s}");
    press(&mut ui, &app, &[KeyCode::Char('N')]).await;
    assert!(draw(&ui).contains("2/11"));
    press(&mut ui, &app, &[KeyCode::Esc]).await;
    assert!(ui.find.hits.is_empty());
    assert_eq!(ui.focus, Focus::Page, "the first Esc only clears the matches");
    press(&mut ui, &app, &[KeyCode::Esc]).await;
    assert_eq!(ui.focus, Focus::Results);
}

#[tokio::test]
async fn after_find_tab_ctrl_l_and_a_click_go_back_to_the_search_box() {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let (_d, app) = books().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    read(&mut ui, &app, "Alpha").await;

    press(&mut ui, &app, &[KeyCode::Char('/')]).await;
    typed(&mut ui, &app, "line").await;
    assert!(draw(&ui).contains("Tab search"));
    press(&mut ui, &app, &[KeyCode::Tab]).await;
    assert_eq!(ui.focus, Focus::Results);
    typed(&mut ui, &app, "x").await;
    assert_eq!(ui.query(), "Alphax", "typing goes to the search box again");

    read(&mut ui, &app, "Alpha").await;
    press(&mut ui, &app, &[KeyCode::Char('/')]).await;
    typed(&mut ui, &app, "line").await;
    press(&mut ui, &app, &[KeyCode::Enter, KeyCode::Tab]).await;
    assert_eq!(ui.focus, Focus::Results);

    read(&mut ui, &app, "Alpha").await;
    ui.key(&app, KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL)).await.unwrap();
    assert_eq!(ui.focus, Focus::Results);

    read(&mut ui, &app, "Alpha").await;
    draw(&ui);
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 20,
        row: 1,
        modifiers: KeyModifiers::NONE,
    };
    ui.mouse(&app, click).await.unwrap();
    assert_eq!(ui.focus, Focus::Results, "a click on the search box");
}
