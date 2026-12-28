use super::*;
use egui::ImeEvent;

fn preedit(text: &str) -> Event {
    Event::Ime(ImeEvent::Preedit {
        text: text.into(),
        active_range_chars: None,
    })
}

fn commit(text: &str) -> Event {
    Event::Ime(ImeEvent::Commit(text.into()))
}

#[test]
fn composed_text_is_shown_in_place_but_is_not_in_the_text() {
    let mut window = Window::new("abc\r\ndef");
    window.select(&[(6, 6), (1, 2)]);
    let geometry = window.frame(vec![preedit("compose")]).geometry;
    assert_eq!(geometry.visible_text(), "acomposec\ndef");
    assert_eq!(window.buffer.text(), "abc\r\ndef");
    let (_, end) = geometry.preedit().unwrap();
    assert_eq!(geometry.caret(2), end);
    assert_eq!(geometry.byte_at(geometry.caret(6).center()), 6);
    assert!(!window.buffer.can_undo());
    let geometry = window.press(Key::Escape, Modifiers::NONE).geometry;
    assert_eq!(geometry.visible_text(), "abc\ndef");
    assert!(window.has_focus());
}

#[test]
fn a_commit_replaces_all_selections_in_one_step() {
    let mut window = Window::new("ab cd");
    window.select(&[(0, 2), (3, 5)]);
    window.frame(vec![preedit("か"), preedit("漢"), commit("漢")]);
    assert_eq!(window.buffer.text(), "漢 漢");
    window.buffer.undo();
    assert_eq!(window.buffer.text(), "ab cd");
    // Without composing first, as from a list of emoji.
    window.select(&[(5, 5)]);
    window.frame(vec![commit("🌍")]);
    assert_eq!(window.buffer.text(), "ab cd🌍");
    // Not taken for a typed bracket.
    window.frame(vec![commit("(")]);
    assert_eq!(window.buffer.text(), "ab cd🌍(");
}

#[test]
fn a_dismissed_composition_leaves_no_trace() {
    let mut window = Window::new("selected");
    window.select(&[(0, 8)]);
    window.frame(vec![preedit("h"), preedit("")]);
    assert!(window.editor.composition.is_none());
    assert_eq!(window.buffer.text(), "selected");
    assert_eq!(window.selections(), [(0, 8)]);
    assert!(!window.buffer.can_undo());
    window.type_text("é");
    assert_eq!(window.buffer.text(), "é");
}

#[test]
fn a_click_ends_it_and_goes_where_the_text_was_seen() {
    let mut window = Window::new("abcd");
    window.select(&[(1, 1)]);
    let geometry = window.frame(vec![preedit("composition")]).geometry;
    let point = geometry.caret(3).center();
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.selections(), [(3, 3)]);
    assert!(window.editor.composition.is_none());
    assert_eq!(window.buffer.text(), "abcd");
}

#[test]
fn it_ends_with_the_text_the_caret_or_the_keyboard_it_was_for() {
    for reason in ["text", "caret", "keyboard", "window"] {
        let mut window = Window::new("abc");
        window.frame(vec![preedit("漢")]);
        match reason {
            "text" => assert!(window.buffer.replace_document("other").unwrap()),
            "caret" => window.select(&[(1, 1)]),
            "keyboard" => window.focus("elsewhere"),
            _ => window.focused = false,
        }
        let (shown, output) = window.output(vec![]);
        assert!(window.editor.composition.is_none(), "{reason}");
        assert!(!shown.geometry.visible_text().contains('漢'), "{reason}");
        if ["keyboard", "window"].contains(&reason) {
            assert!(output.platform_output.ime.is_none(), "{reason}");
        }
        output.drop_without_applying_deltas();
    }
}

#[test]
fn suggestions_are_shown_at_the_primary_caret() {
    let mut window = Window::new("abc\ndef");
    window.select(&[(0, 0), (4, 4)]);
    let (shown, output) = window.output(vec![preedit("候補")]);
    let place = output.platform_output.ime.as_ref().unwrap().cursor_rect;
    let caret = shown.geometry.caret(4);
    assert_eq!(place.top(), caret.top());
    assert!(place.left() >= caret.left());
    let (start, end) = shown.geometry.preedit().unwrap();
    assert!(end.left() > start.left());
    output.drop_without_applying_deltas();
}

#[test]
fn text_around_the_caret_is_deleted_on_request() {
    let mut window = Window::new("abcdef");
    window.select(&[(3, 3)]);
    window.frame(vec![Event::Ime(ImeEvent::DeleteSurrounding {
        before_chars: 2,
        after_chars: 1,
    })]);
    assert_eq!(window.buffer.text(), "aef");
}
