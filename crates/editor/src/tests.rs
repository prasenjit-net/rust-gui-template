//! The editor in a window without a screen: events go in, and what is checked is
//! the text, the selections and what was painted.
mod accessibility;
mod cues;
mod folding;
mod ime;
mod keyboard;
mod pointer;
mod random;

use crate::{Buffer, Editor, Options, Selection, Shown, SyntaxColors, text::syntax::Language};
use egui::{
    Color32, Context, Event, FullOutput, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect,
    epaint::Shape, vec2,
};

const NAME: &str = "test";

struct Window {
    ctx: Context,
    editor: Editor,
    buffer: Buffer,
    width: f32,
    focused: bool,
    enabled: bool,
}

impl Window {
    /// With the keyboard in the editor and the caret at the beginning.
    fn new(text: &str) -> Self {
        let mut window = Self {
            ctx: Context::default(),
            editor: Editor::default(),
            buffer: Buffer::new(text.into()),
            width: 500.0,
            focused: true,
            enabled: true,
        };
        window.frame(vec![]);
        window.focus(NAME);
        window.frame(vec![]);
        window
    }

    fn focus(&self, name: &str) {
        self.ctx
            .memory_mut(|memory| memory.request_focus(Id::unique(name)));
    }

    fn has_focus(&self) -> bool {
        self.ctx.memory(|memory| memory.has_focus(Id::unique(NAME)))
    }

    fn output(&mut self, mut events: Vec<Event>) -> (Shown, FullOutput) {
        let mut shown = None;
        let modifiers = events.iter().rev().find_map(|event| match event {
            Event::PointerButton { modifiers, .. } | Event::Key { modifiers, .. } => {
                Some(*modifiers)
            }
            _ => None,
        });
        events.insert(0, Event::ModifiersChanged(modifiers.unwrap_or_default()));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, 250.0))),
            focused: self.focused,
            events,
            ..Default::default()
        };
        let output = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(self.enabled, |ui| {
                    shown = Some(self.editor.show(ui, Id::unique(NAME), &mut self.buffer));
                });
            });
        });
        (shown.unwrap(), output)
    }

    fn frame(&mut self, events: Vec<Event>) -> Shown {
        let (shown, output) = self.output(events);
        output.drop_without_applying_deltas();
        shown
    }

    /// What is painted, with the commands given out.
    fn shapes(&mut self) -> Vec<Shape> {
        let (_, output) = self.output(vec![]);
        let shapes = output.shapes.iter().map(|clipped| clipped.shape.clone());
        let shapes = shapes.collect();
        output.drop_without_applying_deltas();
        shapes
    }

    fn type_text(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.into())]);
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) -> Shown {
        self.frame(vec![pressed(key, modifiers)])
    }

    fn select(&mut self, selections: &[(usize, usize)]) {
        let selections = selections.iter();
        let selections = selections.map(|(anchor, head)| selection(*anchor, *head));
        let selections: Vec<_> = selections.collect();
        let last = selections.len() - 1;
        self.buffer.set_selections(selections, last).unwrap();
        self.frame(vec![]);
    }

    fn selections(&self) -> Vec<(usize, usize)> {
        let all = self.buffer.selections().all().iter();
        all.map(|one| (one.anchor, one.head)).collect()
    }

    /// The middle of the caret at this byte.
    fn at(&mut self, byte: usize) -> Pos2 {
        self.frame(vec![]).geometry.caret(byte).center()
    }
}

fn selection(anchor: usize, head: usize) -> Selection {
    Selection { anchor, head }
}

fn pressed(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn button(pos: Pos2, pressed: bool, modifiers: Modifiers) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    }
}

fn click(pos: Pos2, modifiers: Modifiers) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        button(pos, true, modifiers),
        button(pos, false, modifiers),
    ]
}

fn colors() -> SyntaxColors {
    SyntaxColors {
        comment: Color32::GREEN,
        string: Color32::YELLOW,
        number: Color32::LIGHT_BLUE,
        keyword: Color32::RED,
        type_name: Color32::BLUE,
        function: Color32::GOLD,
        property: Color32::KHAKI,
        tag: Color32::LIGHT_GREEN,
    }
}

#[test]
fn colors_of_code_do_not_move_it() {
    let mut window = Window::new("// 🌍\r\nfn main() { let x = 42; }");
    let plain = window.frame(vec![]).geometry.caret(20);
    window.editor.options.language = Language::Rust;
    window.editor.options.syntax = Some(colors());
    let geometry = window.frame(vec![]).geometry;
    let job = &geometry.galley().job;
    for (part, color) in [
        ("// 🌍", Color32::GREEN),
        ("fn", Color32::RED),
        ("42", Color32::LIGHT_BLUE),
    ] {
        assert!(job.sections.iter().any(|section| {
            let text = &job.text[section.byte_range.start.0..section.byte_range.end.0];
            text == part && section.format.color == color
        }));
    }
    assert_eq!(geometry.caret(20), plain);
    assert!(!window.buffer.is_dirty());
}

#[test]
fn a_larger_font_moves_the_text_only() {
    let mut window = Window::new("one\r\ntwo e\u{301} text");
    window.type_text("x");
    let before = window.frame(vec![]).geometry.size();
    let selections = window.selections();
    window.editor.options = Options {
        font: egui::FontId::monospace(24.0),
        line_height: 32.0,
        ..Default::default()
    };
    let after = window.frame(vec![]).geometry.size();
    assert!(after.x > before.x && after.y > before.y);
    assert_eq!(window.buffer.text(), "xone\r\ntwo e\u{301} text");
    assert_eq!(window.selections(), selections);
}

#[test]
fn every_place_for_a_caret_can_be_clicked() {
    let text = "aé\r\n漢e\u{301}🌍\r\n";
    let mut window = Window::new(text);
    let geometry = window.frame(vec![]).geometry;
    for byte in [0, 1, 3, 5, 8, 11, 15, 17] {
        assert_eq!(geometry.byte_at(geometry.caret(byte).center()), byte);
    }
    // Between a letter and its accent there is none.
    let accent = geometry.caret(9).center();
    assert!([8, 11].contains(&geometry.byte_at(accent)));
}

#[test]
fn an_accent_without_a_letter_does_not_move_the_rest() {
    let mut window = Window::new("\u{301}ab\ncd");
    let geometry = window.frame(vec![]).geometry;
    assert_eq!(geometry.byte_at(geometry.caret(4).center()), 4);
    for byte in [5, 6, 7] {
        assert_eq!(geometry.byte_at(geometry.caret(byte).center()), byte);
    }
}

#[test]
fn only_the_numbers_in_view_are_painted() {
    let mut window = Window::new(&"\n".repeat(1_000));
    let numbers: Vec<usize> = window
        .shapes()
        .iter()
        .filter_map(|shape| match shape {
            Shape::Text(text) => text.galley.text().parse().ok(),
            _ => None,
        })
        .collect();
    assert_eq!(numbers.first(), Some(&1));
    assert!((10..20).contains(&numbers.len()), "{numbers:?}");
}

#[test]
fn another_text_in_the_same_editor_is_shown_at_once() {
    let mut window = Window::new("first");
    window.buffer = Buffer::new("other".into());
    assert_eq!(window.frame(vec![]).geometry.visible_text(), "other");
}

#[test]
fn a_disabled_editor_takes_no_input() {
    let mut window = Window::new("abc");
    window.enabled = false;
    let point = window.at(2);
    let mut events = click(point, Modifiers::NONE);
    events.push(Event::Text("no".into()));
    events.push(Event::Ime(egui::ImeEvent::Commit("no".into())));
    let (_, output) = window.output(events);
    assert!(output.platform_output.ime.is_none());
    assert_ne!(output.platform_output.cursor_icon, egui::CursorIcon::Text);
    output.drop_without_applying_deltas();
    assert_eq!(window.buffer.text(), "abc");
    assert_eq!(window.selections(), [(0, 0)]);
}
