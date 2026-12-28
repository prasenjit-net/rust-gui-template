use super::*;

#[test]
fn typing_is_one_step_to_undo() {
    let mut window = Window::new("");
    window.frame(vec![
        pressed(Key::A, Modifiers::NONE),
        Event::Text("a".into()),
    ]);
    window.type_text("b");
    window.press(Key::Z, Modifiers::COMMAND);
    assert_eq!(window.buffer.text(), "");
    assert!(!window.buffer.can_undo());
    window.press(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(window.buffer.text(), "ab");
}

#[test]
fn copying_pasting_and_leaving_begin_a_new_step() {
    let mut window = Window::new("");
    window.frame(vec![
        Event::Text("a".into()),
        Event::Copy,
        Event::Text("b".into()),
        Event::Paste("P".into()),
        Event::Text("c".into()),
    ]);
    window.focus("elsewhere");
    window.frame(vec![]);
    window.focus(NAME);
    window.type_text("d");
    for expected in ["abPc", "abP", "ab", "a", ""] {
        window.buffer.undo();
        assert_eq!(window.buffer.text(), expected);
    }
}

#[test]
fn text_for_another_field_is_left_alone() {
    let mut window = Window::new("abc");
    window.focus("elsewhere");
    window.frame(vec![Event::Text("x".into()), Event::Cut]);
    assert_eq!(window.buffer.text(), "abc");
}

#[test]
fn pairs_are_closed_and_typed_over() {
    let mut window = Window::new("a\nb");
    window.select(&[(1, 1), (3, 3)]);
    window.type_text("(");
    assert_eq!(window.buffer.text(), "a()\nb()");
    window.type_text(")");
    assert_eq!(window.buffer.text(), "a()\nb()");
    assert_eq!(window.selections(), [(3, 3), (7, 7)]);
    window.buffer.undo();
    assert_eq!(window.buffer.text(), "a\nb");
    window.editor.options.close_pairs = false;
    window.type_text("(");
    assert_eq!(window.buffer.text(), "a(\nb(");
}

#[test]
fn an_apostrophe_is_not_a_pair() {
    let mut window = Window::new("dont");
    window.select(&[(3, 3)]);
    window.type_text("'");
    assert_eq!(window.buffer.text(), "don't");
}

#[test]
fn enter_keeps_the_indentation_and_tab_adds_to_it() {
    let mut window = Window::new("    a\n    b");
    window.select(&[(5, 5), (11, 11)]);
    window.press(Key::Enter, Modifiers::NONE);
    assert_eq!(window.buffer.text(), "    a\n    \n    b\n    ");
    window.press(Key::Tab, Modifiers::NONE);
    assert_eq!(window.buffer.text(), "    a\n        \n    b\n        ");
    window.press(Key::Tab, Modifiers::SHIFT);
    assert_eq!(window.buffer.text(), "    a\n    \n    b\n    ");
    assert!(window.has_focus());
}

#[test]
fn tab_indents_the_selected_lines() {
    let mut window = Window::new("a\nb\nc");
    window.select(&[(0, 3)]);
    window.press(Key::Tab, Modifiers::NONE);
    assert_eq!(window.buffer.text(), "    a\n    b\nc");
}

#[test]
fn escape_ends_with_one_caret_and_then_leaves() {
    let mut window = Window::new("one two");
    window.select(&[(0, 0), (4, 4)]);
    window.press(Key::Escape, Modifiers::NONE);
    assert_eq!(window.selections(), [(4, 4)]);
    assert!(window.has_focus());
    window.press(Key::Escape, Modifiers::NONE);
    assert!(!window.has_focus());
}

#[test]
fn carets_keep_their_column_across_short_lines() {
    let mut window = Window::new("abcdef\nx\nabcdef");
    window.select(&[(5, 5)]);
    window.press(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(window.selections(), [(8, 8)]);
    window.frame(vec![]);
    window.press(Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(window.selections(), [(8, 14)]);
    // A move to the side begins a new column.
    window.press(Key::ArrowUp, Modifiers::NONE);
    window.press(Key::ArrowLeft, Modifiers::NONE);
    window.press(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(window.selections(), [(0, 0)]);
}

#[test]
fn up_and_down_go_on_to_the_ends_of_the_text() {
    let mut window = Window::new("abc\ndef");
    window.select(&[(2, 2)]);
    window.press(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(window.selections(), [(0, 0)]);
    window.select(&[(5, 5)]);
    window.press(Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(window.selections(), [(5, 7)]);
}

fn more_carets() -> Modifiers {
    if cfg!(target_os = "macos") {
        Modifiers::ALT | Modifiers::MAC_CMD | Modifiers::COMMAND
    } else if cfg!(target_os = "windows") {
        Modifiers::ALT | Modifiers::CTRL | Modifiers::COMMAND
    } else {
        Modifiers::ALT | Modifiers::SHIFT
    }
}

#[test]
fn carets_are_added_above_and_below() {
    let mut window = Window::new("abcd\nx\nabcd");
    window.select(&[(3, 3)]);
    for _ in 0..3 {
        window.press(Key::ArrowDown, more_carets());
    }
    assert_eq!(window.selections(), [(3, 3), (6, 6), (10, 10)]);
    window.type_text("-");
    assert_eq!(window.buffer.text(), "abc-d\nx-\nabc-d");
    window.select(&[(9, 9)]);
    window.press(Key::ArrowUp, more_carets());
    assert_eq!(window.buffer.selections().primary_index(), 0);
}

#[test]
fn occurrences_are_selected_one_by_one_or_all() {
    let mut window = Window::new("go stop go went go");
    window.press(Key::D, Modifiers::COMMAND);
    assert_eq!(window.selections(), [(0, 2)]);
    window.press(Key::D, Modifiers::COMMAND);
    assert_eq!(window.selections(), [(0, 2), (8, 10)]);
    window.press(Key::L, Modifiers::COMMAND | Modifiers::SHIFT);
    window.type_text("x");
    assert_eq!(window.buffer.text(), "x stop x went x");
}

#[test]
fn selected_lines_get_carets_without_the_accent_of_the_key() {
    let mut window = Window::new("one\ntwo");
    window.select(&[(0, 7)]);
    window.press(Key::I, Modifiers::ALT | Modifiers::SHIFT);
    window.type_text("ˆ");
    assert_eq!(window.selections(), [(3, 3), (7, 7)]);
    window.type_text("ˆ");
    assert_eq!(window.buffer.text(), "oneˆ\ntwoˆ");
}

#[test]
fn a_page_is_what_fits_in_the_view() {
    let mut window = Window::new(&"row\n".repeat(100));
    window.press(Key::PageDown, Modifiers::NONE);
    let row = window.selections()[0].0 / 4;
    assert!((5..15).contains(&row), "{row}");
    window.press(Key::PageUp, Modifiers::NONE);
    assert_eq!(window.selections(), [(0, 0)]);
}

#[test]
fn the_caret_stays_in_view() {
    let mut window = Window::new(&("a".repeat(200) + &"\nb".repeat(100)));
    let in_view = |window: &mut Window| {
        window.frame(vec![]);
        let shown = window.frame(vec![]);
        let caret = window.buffer.selections().primary().head;
        assert!(shown.clip.contains_rect(shown.geometry.caret(caret)));
    };
    for key in [Key::End, Key::Home, Key::End, Key::ArrowDown] {
        window.press(key, Modifiers::NONE);
        in_view(&mut window);
    }
    let end = window.buffer.text().len();
    window.select(&[(end, end)]);
    window.press(Key::Enter, Modifiers::NONE);
    in_view(&mut window);
    window.editor.reveal(0);
    window.frame(vec![]);
    let shown = window.frame(vec![]);
    assert!(shown.clip.contains_rect(shown.geometry.caret(0)));
}
