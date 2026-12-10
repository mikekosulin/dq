use dq_app::App;
use dq_tui::{Focus, Item, Screen, Ui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

async fn two_docsets() -> (tempfile::TempDir, App) {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("alpha", &dq_testkit::demo_dir()).await.unwrap();
    app.import_devdocs_dir("beta", &dq_testkit::demo_dir()).await.unwrap();
    (data, app)
}

struct T {
    _d: tempfile::TempDir,
    app: App,
    ui: Ui,
    term: Terminal<TestBackend>,
}

async fn t() -> T {
    let (d, app) = two_docsets().await;
    let mut ui = Ui::new();
    ui.start(&app, std::path::Path::new("/")).unwrap();
    T { _d: d, app, ui, term: Terminal::new(TestBackend::new(110, 24)).unwrap() }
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
        let x = line[..line.find(text).unwrap()].chars().count() as u16 + text.chars().count() as u16 - 1;
        let m = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        };
        self.ui.mouse(&self.app, m).await.unwrap();
    }

    async fn click_in_row(&mut self, row: usize, text: &str) {
        let s = self.screen();
        let line = &s[row];
        let i = line.find(text).unwrap_or_else(|| panic!("{text} not in {line}"));
        let x = line[..i].chars().count() as u16 + text.chars().count() as u16 - 1;
        let m = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: row as u16,
            modifiers: KeyModifiers::NONE,
        };
        self.ui.mouse(&self.app, m).await.unwrap();
    }

    async fn key(&mut self, code: KeyCode, mods: KeyModifiers) {
        self.ui.key(&self.app, KeyEvent::new(code, mods)).await.unwrap();
    }

    async fn typed(&mut self, s: &str) {
        for c in s.chars() {
            self.key(KeyCode::Char(c), KeyModifiers::NONE).await;
        }
    }

    fn docsets(&self) -> Vec<String> {
        let mut d: Vec<String> = self
            .ui
            .items
            .iter()
            .map(|i| match i {
                Item::Symbol(e) => e.docset.to_string(),
                Item::Section(h) => h.docset.to_string(),
                _ => "?".into(),
            })
            .collect();
        d.sort();
        d.dedup();
        d
    }
}

#[tokio::test]
async fn chips_under_the_search_box_limit_the_search() {
    let mut t = t().await;
    t.typed("push").await;
    assert_eq!(t.docsets(), ["alpha", "beta"]);
    let s = t.screen();
    assert!(s[4].contains("in: all · alpha · beta"), "{}", s[4]);
    t.click_in_row(4, "beta").await;
    assert_eq!(t.docsets(), ["beta"]);
    t.click_in_row(4, "alpha").await;
    assert_eq!(t.docsets(), ["alpha", "beta"]);
    t.click_in_row(4, "all").await;
    assert!(t.ui.scope.is_empty());
    t.key(KeyCode::Char('s'), KeyModifiers::CONTROL).await;
    assert_eq!(t.docsets(), ["alpha"]);
    t.key(KeyCode::Char('s'), KeyModifiers::CONTROL).await;
    assert_eq!(t.docsets(), ["beta"]);
    t.key(KeyCode::Char('s'), KeyModifiers::CONTROL).await;
    assert!(t.ui.scope.is_empty());
    assert_eq!(t.ui.query(), "push");
}

#[tokio::test]
async fn bookmarks_by_key_or_star_and_list_first_on_an_empty_query() {
    let mut t = t().await;
    t.typed("Vec").await;
    t.key(KeyCode::Enter, KeyModifiers::NONE).await;
    assert!(t.screen().join("\n").contains("☆┌─┐Vec"));
    t.key(KeyCode::Char('m'), KeyModifiers::NONE).await;
    assert!(t.screen().join("\n").contains("★┌─┐Vec"));
    t.key(KeyCode::Esc, KeyModifiers::NONE).await;
    t.key(KeyCode::Char('c'), KeyModifiers::NONE).await;
    assert!(matches!(&t.ui.items[0], Item::Saved(v) if v.title == "Vec"));
    assert!(t.screen().join("\n").contains("bookmarks┌─┐1"));

    let mut again = Ui::new();
    again.start(&t.app, std::path::Path::new("/")).unwrap();
    assert!(matches!(&again.items[0], Item::Saved(_)), "bookmarks are kept");

    t.key(KeyCode::Enter, KeyModifiers::NONE).await;
    assert_eq!(t.ui.focus, Focus::Page);
    t.click("┐★").await;
    assert!(t.ui.history.bookmarks.is_empty());
}

#[tokio::test]
async fn the_accent_color_is_a_setting() {
    let mut t = t().await;
    t.key(KeyCode::Char('3'), KeyModifiers::ALT).await;
    assert_eq!(t.ui.screen, Screen::Settings);
    let s = t.screen().join("\n");
    assert!(s.contains("Accent color") && s.contains("cyan"), "{s}");
    t.click("Accent color").await;
    t.key(KeyCode::Right, KeyModifiers::NONE).await;
    assert_eq!(t.ui.settings.accent, 1);
    assert!(t.screen().join("\n").contains("green"));
    let saved = dq_tui::Settings::load(t._d.path());
    assert_eq!(saved.accent, 1);
    let row = t.screen().iter().position(|l| l.contains("Accent color")).unwrap();
    t.click_in_row(row, " ›").await;
    assert_eq!(t.ui.settings.accent, 2, "a click on › goes to the next color");
    dq_tui::render::set_accent(0);
}
