use super::*;
use crate::CURRENT_LINE_TINT;

const TEXT: &str = "fn main() {\n    if x {\n        a();\n\n        b();\n    }\n}\n";

fn bands(window: &mut Window) -> Vec<Rect> {
    let color = window.ctx.global_style().visuals.text_color();
    let color = color.gamma_multiply(CURRENT_LINE_TINT);
    let bands = window.shapes().into_iter().filter_map(|shape| match shape {
        Shape::Rect(shape) if shape.fill == color => Some(shape.rect),
        _ => None,
    });
    bands.collect()
}

/// The places and colors of the guides in each row.
fn guides(window: &mut Window) -> Vec<Vec<(f32, Color32)>> {
    let geometry = window.frame(vec![]).geometry;
    let shapes = window.shapes();
    let rows = (0..geometry.row_count()).map(|row| {
        let top = geometry.row(row).top();
        let guides = shapes.iter().filter_map(|shape| match shape {
            Shape::LineSegment { points, stroke }
                if points[0].x == points[1].x && points[0].y == top && stroke.width == 1.0 =>
            {
                Some((points[0].x, stroke.color))
            }
            _ => None,
        });
        guides.collect()
    });
    rows.collect()
}

#[test]
fn the_line_of_the_caret_is_marked() {
    let mut window = Window::new(TEXT);
    window.press(Key::ArrowDown, Modifiers::NONE);
    let row = window.frame(vec![]).geometry.row(1);
    let found = bands(&mut window);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].y_range(), row.y_range());
    window.press(Key::A, Modifiers::COMMAND);
    assert!(bands(&mut window).is_empty(), "the selection is enough");
    window.select(&[(0, 0)]);
    window.focus("elsewhere");
    assert!(bands(&mut window).is_empty());
}

#[test]
fn guides_run_through_blocks_and_their_empty_lines() {
    let mut window = Window::new(TEXT);
    // Away from the caret, whose line is as thin and tall.
    window.focus("elsewhere");
    let guides = guides(&mut window);
    let counts: Vec<_> = guides.iter().map(Vec::len).collect();
    assert_eq!(counts, [0, 1, 2, 2, 2, 1, 0, 0]);
    let geometry = window.frame(vec![]).geometry;
    let step = geometry.row_width(2, 4);
    assert!((guides[2][1].0 - guides[2][0].0 - step).abs() < 1.5);
}

#[test]
fn the_guide_of_the_block_around_the_caret_is_stronger() {
    let mut window = Window::new(TEXT);
    let byte = TEXT.find("a()").unwrap();
    window.select(&[(byte, byte)]);
    let strong = window.ctx.global_style().visuals.text_color();
    let strong = strong.gamma_multiply(0.38);
    let guides = guides(&mut window);
    let count = |row: usize| guides[row].iter().filter(|(_, color)| *color == strong);
    let counts: Vec<_> = (0..8).map(|row| count(row).count()).collect();
    assert_eq!(counts, [0, 0, 1, 1, 1, 0, 0, 0]);
}

#[test]
fn tabs_have_guides_too() {
    let mut window = Window::new("a {\n\tb {\n\t\tc\n\t}\n}\n");
    window.focus("elsewhere");
    let counts: Vec<_> = guides(&mut window).iter().map(Vec::len).collect();
    assert_eq!(counts, [0, 1, 2, 1, 0, 0]);
}

#[test]
fn the_bracket_that_belongs_to_the_one_at_the_caret_is_framed() {
    let text = "fn main() { // }\r\n  let x = \"}\";\r\n}";
    let mut window = Window::new(text);
    window.editor.options.language = Language::Rust;
    let open = text.find('{').unwrap();
    window.select(&[(open, open)]);
    let geometry = window.frame(vec![]).geometry;
    let frames: Vec<_> = window
        .shapes()
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(shape) if shape.stroke.width == 1.0 && shape.rect.width() < 20.0 => {
                Some(geometry.byte_at(shape.rect.left_center()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(frames, [open, text.len() - 1]);
}
