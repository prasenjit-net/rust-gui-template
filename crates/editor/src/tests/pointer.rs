use super::*;
use egui::{CursorIcon, pos2};

#[test]
fn the_text_and_the_space_around_it_have_a_text_cursor() {
    let mut window = Window::new(&("long ".repeat(100) + &"\nrow".repeat(100)));
    let shown = window.frame(vec![]);
    let clip = shown.clip;
    let mut cursor_at = |point| {
        window.frame(vec![Event::PointerMoved(point)]);
        let (_, output) = window.output(vec![]);
        let cursor = output.platform_output.cursor_icon;
        output.drop_without_applying_deltas();
        cursor
    };
    assert_eq!(cursor_at(clip.center()), CursorIcon::Text);
    let numbers = clip.left_center() - vec2(8.0, 0.0);
    assert_ne!(cursor_at(numbers), CursorIcon::Text);
    let scroll_bar = clip.right_center() + vec2(3.0, 0.0);
    assert_ne!(cursor_at(scroll_bar), CursorIcon::Text);
}

#[test]
fn a_click_sets_the_caret_and_one_below_the_text_goes_to_its_end() {
    let mut window = Window::new("one\ntwo");
    window.select(&[(0, 0), (5, 5)]);
    let point = window.at(2);
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.selections(), [(2, 2)]);
    let below = window.frame(vec![]).clip.right_bottom() - vec2(5.0, 5.0);
    window.frame(click(below, Modifiers::NONE));
    assert_eq!(window.selections(), [(7, 7)]);
}

#[test]
fn scroll_bars_do_not_move_the_caret() {
    let mut window = Window::new(&("long ".repeat(100) + &"\nrow".repeat(100)));
    let clip = window.frame(vec![]).clip;
    for point in [
        clip.right_center() + vec2(5.0, 0.0),
        clip.center_bottom() + vec2(0.0, 5.0),
    ] {
        window.frame(click(point, Modifiers::NONE));
        assert_eq!(window.selections(), [(0, 0)]);
    }
}

#[test]
fn dragging_selects_and_shift_goes_on_from_the_anchor() {
    let mut window = Window::new("one two three");
    let (from, to, last) = (window.at(4), window.at(7), window.at(13));
    window.frame(vec![
        Event::PointerMoved(from),
        button(from, true, Modifiers::NONE),
    ]);
    window.frame(vec![Event::PointerMoved(to)]);
    window.frame(vec![button(to, false, Modifiers::NONE)]);
    assert_eq!(window.selections(), [(4, 7)]);
    window.frame(vec![Event::PointerMoved(last)]);
    assert_eq!(window.selections(), [(4, 7)], "the button is up");
    window.frame(click(last, Modifiers::SHIFT));
    assert_eq!(window.selections(), [(4, 13)]);
}

#[test]
fn two_clicks_select_a_word_and_three_a_line() {
    let mut window = Window::new("one two\nthree");
    let point = window.at(5);
    window.frame(click(point, Modifiers::NONE));
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.selections(), [(4, 7)]);
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.selections(), [(0, 8)]);
}

#[test]
fn alt_adds_carets_and_selections_that_are_edited_together() {
    let mut window = Window::new("one two three");
    window.select(&[(0, 3)]);
    let (from, to) = (window.at(8), window.at(13));
    window.frame(vec![
        Event::PointerMoved(from),
        button(from, true, Modifiers::ALT),
    ]);
    window.frame(vec![Event::PointerMoved(to)]);
    window.frame(vec![button(to, false, Modifiers::ALT)]);
    assert_eq!(window.selections(), [(0, 3), (8, 13)]);
    window.type_text("x");
    assert_eq!(window.buffer.text(), "x two x");
    window.press(Key::Z, Modifiers::COMMAND);
    assert_eq!(window.buffer.text(), "one two three");
    assert_eq!(window.selections(), [(0, 3), (8, 13)]);
}

#[test]
fn shift_and_alt_select_a_block() {
    let mut window = Window::new("abcd\nefgh\nijkl");
    let (from, to) = (window.at(1), window.at(13));
    let keys = Modifiers::ALT | Modifiers::SHIFT;
    window.frame(vec![Event::PointerMoved(from), button(from, true, keys)]);
    window.frame(vec![Event::PointerMoved(to)]);
    window.frame(vec![button(to, false, keys)]);
    assert_eq!(window.selections(), [(1, 3), (6, 8), (11, 13)]);
    window.frame(vec![Event::Cut]);
    assert_eq!(window.buffer.text(), "ad\neh\nil");
    window.select(&[(0, 0), (3, 3), (6, 6)]);
    window.frame(vec![Event::Paste("bc\nfg\njk".into())]);
    assert_eq!(window.buffer.text(), "bcad\nfgeh\njkil");
}

#[test]
fn the_right_button_keeps_the_selection() {
    let mut window = Window::new("one two");
    window.select(&[(0, 3)]);
    let pos = window.at(1);
    window.frame(vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    assert_eq!(window.selections(), [(0, 3)]);
}

#[test]
fn line_numbers_select_whole_lines() {
    let mut window = Window::new("one\r\ntwo\r\nthree");
    let shown = window.frame(vec![]);
    let x = shown.clip.left() - 10.0;
    let row = |row| pos2(x, shown.geometry.row(row).center().y);
    window.frame(click(row(1), Modifiers::NONE));
    assert_eq!(window.selections(), [(5, 10)]);
    window.frame(vec![]);
    window.frame(click(row(0), Modifiers::SHIFT));
    assert_eq!(window.selections(), [(10, 0)]);
    assert!(!window.buffer.is_dirty());
}

#[test]
fn dragging_out_of_the_view_scrolls() {
    let mut window = Window::new(&"row\n".repeat(200));
    let shown = window.frame(vec![]);
    let from = shown.geometry.caret(0).center();
    let below = shown.clip.center_bottom() + vec2(0.0, 40.0);
    window.frame(vec![
        Event::PointerMoved(from),
        button(from, true, Modifiers::NONE),
    ]);
    window.frame(vec![Event::PointerMoved(below)]);
    for _ in 0..30 {
        window.frame(vec![]);
    }
    let head = window.buffer.selections().primary().head;
    assert!(head > 20 * 4, "{head}");
    let geometry = window.frame(vec![]).geometry;
    assert!(geometry.origin.y < shown.geometry.origin.y - 200.0);
}

#[test]
fn scrolling_keeps_the_numbers_in_place_and_clicks_on_the_text() {
    let text = "long code ".repeat(70) + &"\nrows".repeat(60);
    let mut window = Window::new(&text);
    window.width = 300.0;
    // The scroll bars slide in.
    for _ in 0..20 {
        window.frame(vec![]);
    }
    let before = window.frame(vec![]);
    window.frame(vec![
        Event::PointerMoved(before.clip.center()),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(-80.0, 0.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        },
    ]);
    for _ in 0..20 {
        window.frame(vec![]);
    }
    let after = window.frame(vec![]);
    assert!(after.geometry.origin.x < before.geometry.origin.x - 20.0);
    assert_eq!(after.clip, before.clip);
    let point = after.geometry.caret(30).center();
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.selections(), [(30, 30)]);
}

#[test]
fn another_window_in_front_ends_a_drag() {
    let mut window = Window::new("one two");
    let (from, to) = (window.at(0), window.at(3));
    window.frame(vec![
        Event::PointerMoved(from),
        button(from, true, Modifiers::NONE),
    ]);
    window.focused = false;
    window.frame(vec![Event::Text("x".into())]);
    window.focused = true;
    window.frame(vec![Event::PointerMoved(to)]);
    assert_eq!(window.selections(), [(0, 0)]);
    assert_eq!(window.buffer.text(), "one two");
}

#[test]
fn a_drag_survives_a_change_of_the_text() {
    let mut window = Window::new("one 🌍");
    let (from, to) = (window.at(8), window.at(0));
    window.frame(vec![
        Event::PointerMoved(from),
        button(from, true, Modifiers::NONE),
    ]);
    window.buffer.replace_document("x").unwrap();
    window.frame(vec![Event::PointerMoved(to)]);
    assert_eq!(window.buffer.text(), "x");
}
