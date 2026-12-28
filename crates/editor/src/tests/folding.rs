use super::*;
use egui::pos2;

const TEXT: &str = "fn main() {\r\n  one();\r\n  two();\r\n}\r\nnext();";

/// The arrow of a line.
fn arrow(window: &mut Window, row: usize) -> Pos2 {
    let shown = window.frame(vec![]);
    let left = shown.clip.left() - window.gutter_width();
    pos2(left + 10.0, shown.geometry.row(row).center().y)
}

impl Window {
    fn gutter_width(&mut self) -> f32 {
        let shown = self.frame(vec![]);
        shown.geometry.origin.x.min(shown.clip.left()) - 8.0
    }
}

fn folded() -> Window {
    let mut window = Window::new(TEXT);
    window.editor.options.language = Language::Rust;
    let point = arrow(&mut window, 0);
    window.frame(vec![Event::PointerMoved(point)]);
    window.frame(click(point, Modifiers::NONE));
    window
}

#[test]
fn the_arrow_hides_lines_without_touching_the_text() {
    let mut window = folded();
    let geometry = window.frame(vec![]).geometry;
    assert_eq!(geometry.visible_text(), "fn main() {\n}\nnext();");
    assert_eq!(geometry.line_of_row(1), 4);
    assert_eq!(geometry.line_of_row(2), 5);
    let next = TEXT.find("next").unwrap();
    assert_eq!(geometry.byte_at(geometry.caret(next).center()), next);
    assert!(!window.buffer.is_dirty());
    let point = arrow(&mut window, 0);
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.frame(vec![]).geometry.row_count(), 5);
}

#[test]
fn the_caret_steps_over_a_fold() {
    let mut window = folded();
    window.press(Key::ArrowDown, Modifiers::NONE);
    let close = TEXT.find('}').unwrap();
    assert_eq!(window.selections(), [(close, close)]);
    assert_eq!(window.frame(vec![]).geometry.row_count(), 3);
}

#[test]
fn a_caret_in_a_fold_opens_it() {
    let mut window = folded();
    let two = TEXT.find("two").unwrap();
    window.select(&[(two, two)]);
    assert_eq!(window.frame(vec![]).geometry.row_count(), 5);
    let mut window = folded();
    window.editor.reveal(two);
    assert_eq!(window.frame(vec![]).geometry.row_count(), 5);
    assert_eq!(window.selections(), [(0, 0)]);
}

#[test]
fn folding_takes_the_caret_out() {
    let mut window = Window::new(TEXT);
    window.editor.options.language = Language::Rust;
    let two = TEXT.find("two").unwrap();
    window.select(&[(two, two)]);
    let point = arrow(&mut window, 0);
    window.frame(vec![Event::PointerMoved(point)]);
    window.frame(click(point, Modifiers::NONE));
    assert_eq!(window.frame(vec![]).geometry.row_count(), 3);
    assert_eq!(window.selections(), [(11, 11)]);
}

#[test]
fn folds_move_with_their_lines() {
    let mut window = folded();
    window.press(Key::Enter, Modifiers::NONE);
    let geometry = window.frame(vec![]).geometry;
    assert_eq!(geometry.visible_text(), "\nfn main() {\n}\nnext();");
}

#[test]
fn composing_above_a_fold_keeps_it() {
    let mut window = folded();
    let event = egui::ImeEvent::Preedit {
        text: "漢字".into(),
        active_range_chars: None,
    };
    let geometry = window.frame(vec![Event::Ime(event)]).geometry;
    assert_eq!(geometry.visible_text(), "漢字fn main() {\n}\nnext();");
    let next = TEXT.find("next").unwrap();
    assert_eq!(geometry.byte_at(geometry.caret(next).center()), next);
}
