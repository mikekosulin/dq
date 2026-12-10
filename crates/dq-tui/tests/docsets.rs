use dq_app::{App, Remote};
use dq_core::DocsetId;
use dq_testkit::DevDocsServer;
use dq_tui::{Screen, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::sync::Arc;

struct Env {
    _server: DevDocsServer,
    _data: tempfile::TempDir,
    app: Arc<App>,
    ui: Ui,
}

fn env() -> Env {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = Arc::new(App::open(data.path()).unwrap());
    let ui = Ui::with_remote(Remote::new(&server.url, &server.url));
    Env { _server: server, _data: data, app, ui }
}

impl Env {
    async fn press(&mut self, code: KeyCode) {
        self.ui.key(&self.app, KeyEvent::new(code, KeyModifiers::NONE)).await.unwrap();
    }

    async fn typed(&mut self, text: &str) {
        for c in text.chars() {
            self.press(KeyCode::Char(c)).await;
        }
    }

    fn screen(&self) -> String {
        let mut t = Terminal::new(TestBackend::new(110, 24)).unwrap();
        t.draw(|f| self.ui.draw(f)).unwrap();
        let buf = t.backend().buffer().clone();
        (0..24)
            .map(|y| (0..110).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn installed(&self) -> Vec<String> {
        self.app.installed().unwrap().iter().map(|d| d.to_string()).collect()
    }
}

async fn open_catalog(e: &mut Env) {
    e.app.import_devdocs_dir("local", &dq_testkit::demo_dir()).await.unwrap();
    e.ui.start(&e.app, std::path::Path::new("/")).unwrap();
    e.ui.key(&e.app, KeyEvent::new(KeyCode::Char('2'), KeyModifiers::ALT)).await.unwrap();
    assert_eq!(e.ui.screen, Screen::Docsets);
    e.ui.settle(&e.app).await.unwrap();
}

async fn filter(e: &mut Env, text: &str) {
    e.press(KeyCode::Char('/')).await;
    e.typed(text).await;
    e.press(KeyCode::Enter).await;
}

#[tokio::test]
async fn rows_have_buttons_and_enter_installs_at_once_with_visible_progress() {
    let mut e = env();
    open_catalog(&mut e).await;
    let s = e.screen();
    assert!(s.contains("python~3.13") && s.contains("[ Install ]"), "{s}");
    assert!(!s.contains("[x]") && !s.contains("[ ]"), "no checkboxes:\n{s}");

    filter(&mut e, "react~18").await;
    e.press(KeyCode::Enter).await;
    let s = e.screen();
    assert!(s.contains("queued…") || s.contains("%") || s.contains("indexing"), "{s}");
    assert!(s.contains("downloads"), "a downloads panel shows the work:\n{s}");
    assert!(s.contains("download started"), "{s}");
    e.ui.settle(&e.app).await.unwrap();
    assert_eq!(e.installed(), ["local", "react~18"]);
    let s = e.screen();
    assert!(s.contains("✓ installed") && s.contains("[ remove ]"), "{s}");
    assert!(!s.contains("downloads"), "the panel goes away when idle:\n{s}");

    e.press(KeyCode::Enter).await;
    e.ui.settle(&e.app).await.unwrap();
    assert_eq!(e.installed().len(), 2, "Enter on an installed docset removes nothing");
    assert!(e.screen().contains("Press d to remove"));
}

#[tokio::test]
async fn a_click_on_install_starts_and_remove_asks_first() {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let mut e = env();
    open_catalog(&mut e).await;
    filter(&mut e, "python").await;
    let click = |e: &Env, text: &str, nth: usize| {
        let s = e.screen();
        let (y, line) = s.lines().enumerate().filter(|(_, l)| l.contains(text)).nth(nth).unwrap();
        let x = line[..line.find(text).unwrap()].chars().count() as u16 + 2;
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        }
    };
    let m = click(&e, "[ Install ]", 1);
    e.ui.mouse(&e.app, m).await.unwrap();
    e.ui.settle(&e.app).await.unwrap();
    assert_eq!(e.installed(), ["local", "python~3.12"]);

    let m = click(&e, "[ remove ]", 0);
    e.ui.mouse(&e.app, m).await.unwrap();
    assert!(e.screen().contains("remove? [ yes ] [ no ]"), "{}", e.screen());
    let m = click(&e, "[ no ]", 0);
    e.ui.mouse(&e.app, m).await.unwrap();
    e.ui.settle(&e.app).await.unwrap();
    assert_eq!(e.installed().len(), 2);

    e.press(KeyCode::Down).await;
    e.press(KeyCode::Char('d')).await;
    e.press(KeyCode::Char('y')).await;
    e.ui.settle(&e.app).await.unwrap();
    assert_eq!(e.installed(), ["local"]);
}

#[tokio::test]
async fn u_updates_stale_docsets() {
    let mut e = env();
    e.app.install(&Remote::new(&e._server.url, &e._server.url), "demo").await.unwrap();
    let old = r#"{"id":"demo","name":"Demo","version":null,"release":"1.2.3","attribution":null}"#;
    std::fs::write(e._data.path().join("docsets/demo.json"), old).unwrap();
    e.ui.start(&e.app, std::path::Path::new("/")).unwrap();
    e.ui.key(&e.app, KeyEvent::new(KeyCode::Char('2'), KeyModifiers::ALT)).await.unwrap();
    e.ui.settle(&e.app).await.unwrap();
    assert!(e.screen().contains("update"), "{}", e.screen());
    e.press(KeyCode::Char('u')).await;
    e.ui.settle(&e.app).await.unwrap();
    assert!(e.app.outdated().unwrap().is_empty());
    assert!(e.screen().contains("Updated 1 docsets"), "{}", e.screen());
}

#[tokio::test]
async fn first_run_offers_the_docs_for_the_project_folder() {
    let mut e = env();
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("pyproject.toml"), "[project]\nname='x'\n").unwrap();
    e.ui.start(&e.app, project.path()).unwrap();
    assert_eq!(e.ui.screen, Screen::Docsets);
    assert!(e.ui.library.welcome);
    e.ui.settle(&e.app).await.unwrap();
    let s = e.screen();
    assert!(s.contains("Welcome to dq"), "{s}");
    assert!(s.contains("[ Install the docs for this folder: python~3.13"), "{s}");
    assert!(s.contains("★ for this folder"), "{s}");
    assert!(e.installed().is_empty(), "nothing downloads before you ask");

    e.press(KeyCode::Char('a')).await;
    e.ui.settle(&e.app).await.unwrap();
    assert_eq!(e.installed(), ["python~3.13"]);
    assert!(e.screen().contains("The docs for this folder are installed"));
    e.press(KeyCode::Esc).await;
    assert_eq!(e.ui.screen, Screen::Search);
}

#[tokio::test]
async fn esc_skips_the_welcome_screen() {
    let mut e = env();
    e.ui.start(&e.app, std::path::Path::new("/")).unwrap();
    e.press(KeyCode::Esc).await;
    assert_eq!(e.ui.screen, Screen::Search);
    assert!(e.screen().contains("No docsets yet"));
    let _ = DocsetId::new("x");
}

#[tokio::test]
async fn tabs_switch_with_alt_digits_plain_digits_and_clicks() {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let mut e = env();
    e.app.import_devdocs_dir("local", &dq_testkit::demo_dir()).await.unwrap();
    e.ui.start(&e.app, std::path::Path::new("/")).unwrap();
    let top = e.screen().lines().next().unwrap().to_string();
    assert!(
        top.contains("¹search")
            && top.contains("²docsets")
            && top.contains("³settings")
            && top.contains("1 docset"),
        "{top}"
    );

    e.typed("1").await;
    assert_eq!((e.ui.screen, e.ui.query()), (Screen::Search, "1"), "digits are typed in the search box");
    e.ui.key(&e.app, KeyEvent::new(KeyCode::Char('2'), KeyModifiers::ALT)).await.unwrap();
    assert_eq!(e.ui.screen, Screen::Docsets);
    e.press(KeyCode::Char('1')).await;
    assert_eq!(e.ui.screen, Screen::Search);

    let x = top[..top.find("²docsets").unwrap()].chars().count() as u16 + 2;
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: 0,
        modifiers: KeyModifiers::NONE,
    };
    e.screen();
    e.ui.mouse(&e.app, click).await.unwrap();
    assert_eq!(e.ui.screen, Screen::Docsets);
}
