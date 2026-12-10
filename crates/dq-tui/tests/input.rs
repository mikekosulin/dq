use dq_tui::input::Input;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

const NONE: KeyModifiers = KeyModifiers::NONE;
const CTRL: KeyModifiers = KeyModifiers::CONTROL;
const ALT: KeyModifiers = KeyModifiers::ALT;

fn press(input: &mut Input, code: KeyCode, mods: KeyModifiers) -> bool {
    input.key(KeyEvent::new(code, mods)).expect("key must be handled")
}

fn typed(text: &str) -> Input {
    let mut input = Input::default();
    input.insert(text);
    input
}

fn shown(input: &Input) -> String {
    let (a, b) = input.as_str().split_at(input.cursor());
    format!("{a}|{b}")
}

#[test]
fn typing_inserts_at_the_cursor() {
    let mut input = typed("rby");
    press(&mut input, KeyCode::Left, NONE);
    press(&mut input, KeyCode::Left, NONE);
    assert!(press(&mut input, KeyCode::Char('u'), NONE));
    assert_eq!(shown(&input), "ru|by");
}

#[test]
fn arrows_home_and_end_move_without_changes() {
    let mut input = typed("hash map");
    assert!(!press(&mut input, KeyCode::Home, NONE));
    assert_eq!(shown(&input), "|hash map");
    press(&mut input, KeyCode::Right, NONE);
    assert_eq!(shown(&input), "h|ash map");
    press(&mut input, KeyCode::End, NONE);
    assert_eq!(shown(&input), "hash map|");
    press(&mut input, KeyCode::Char('a'), CTRL);
    assert_eq!(shown(&input), "|hash map");
    press(&mut input, KeyCode::Char('e'), CTRL);
    assert_eq!(shown(&input), "hash map|");
    press(&mut input, KeyCode::Right, NONE);
    assert_eq!(shown(&input), "hash map|");
}

#[test]
fn words_move_with_alt_or_ctrl_arrows_and_alt_b_f() {
    let mut input = typed("ruby:hash each_pair");
    press(&mut input, KeyCode::Left, ALT);
    assert_eq!(shown(&input), "ruby:hash |each_pair");
    press(&mut input, KeyCode::Left, CTRL);
    assert_eq!(shown(&input), "ruby:|hash each_pair");
    press(&mut input, KeyCode::Char('b'), ALT);
    assert_eq!(shown(&input), "|ruby:hash each_pair");
    press(&mut input, KeyCode::Right, ALT);
    assert_eq!(shown(&input), "ruby|:hash each_pair");
    press(&mut input, KeyCode::Char('f'), ALT);
    assert_eq!(shown(&input), "ruby:hash| each_pair");
}

#[test]
fn deleting_chars_words_and_line_parts() {
    let mut input = typed("vec push pop");
    assert!(press(&mut input, KeyCode::Backspace, NONE));
    assert_eq!(shown(&input), "vec push po|");
    assert!(press(&mut input, KeyCode::Char('w'), CTRL));
    assert_eq!(shown(&input), "vec push |");
    assert!(press(&mut input, KeyCode::Backspace, ALT));
    assert_eq!(shown(&input), "vec |");
    press(&mut input, KeyCode::Home, NONE);
    assert!(press(&mut input, KeyCode::Delete, NONE));
    assert_eq!(shown(&input), "|ec ");
    assert!(press(&mut input, KeyCode::Char('d'), ALT));
    assert_eq!(shown(&input), "| ");

    let mut input = typed("abc def");
    press(&mut input, KeyCode::Left, ALT);
    assert!(press(&mut input, KeyCode::Char('k'), CTRL));
    assert_eq!(shown(&input), "abc |");
    press(&mut input, KeyCode::Left, NONE);
    assert!(press(&mut input, KeyCode::Char('u'), CTRL));
    assert_eq!(shown(&input), "| ");
    assert!(!press(&mut input, KeyCode::Backspace, NONE));
}

#[test]
fn multibyte_text_is_safe() {
    let mut input = typed("héllo 世界");
    press(&mut input, KeyCode::Left, NONE);
    assert_eq!(shown(&input), "héllo 世|界");
    press(&mut input, KeyCode::Backspace, NONE);
    assert_eq!(shown(&input), "héllo |界");
    press(&mut input, KeyCode::Home, NONE);
    press(&mut input, KeyCode::Right, NONE);
    press(&mut input, KeyCode::Right, NONE);
    assert_eq!(shown(&input), "hé|llo 界");
}

#[test]
fn pasted_newlines_become_spaces() {
    let mut input = typed("a");
    input.insert("b\r\nc\td");
    assert_eq!(shown(&input), "ab c d|");
}

#[test]
fn other_keys_are_not_handled() {
    let mut input = typed("x");
    assert_eq!(input.key(KeyEvent::new(KeyCode::Up, NONE)), None);
    assert_eq!(input.key(KeyEvent::new(KeyCode::Char('r'), CTRL)), None);
    assert_eq!(input.key(KeyEvent::new(KeyCode::Enter, NONE)), None);
}

#[test]
fn view_keeps_the_cursor_visible_in_a_narrow_box() {
    let input = typed("0123456789");
    assert_eq!(input.view(20), ("0123456789".to_string(), 10));
    let (text, col) = input.view(5);
    assert_eq!((text.as_str(), col), ("6789", 4));
    let mut input = typed("世界世界");
    press(&mut input, KeyCode::Home, NONE);
    assert_eq!(input.view(5), ("世界".to_string(), 0));
}
