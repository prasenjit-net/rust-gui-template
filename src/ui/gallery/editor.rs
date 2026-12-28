//! The editor with its options, to try them out.
use super::{code, group, note, samples};
use crate::ui::{
    editor::style,
    theme::{self, colors},
    widgets,
};
use eframe::egui::{Frame, Id, Stroke, Ui, vec2};
use starter_editor::{Buffer, Editor, Language};

const SAMPLE: &str = r#"/// How far along a trip is.
pub struct Trip {
    stops: Vec<Stop>,
    carrier: String,
}

impl Trip {
    // Counts only the stops that were made on time.
    fn on_time(&self, limit: u32) -> usize {
        let mut count = 0;
        for stop in &self.stops {
            if stop.delay < limit && stop.name != "Harbor" {
                count += 1;
            }
        }
        count
    }
}
"#;

pub(super) struct State {
    editor: Editor,
    buffer: Buffer,
}

impl Default for State {
    fn default() -> Self {
        let mut editor = Editor::default();
        editor.options.name = "Example code".into();
        editor.options.language = Language::Rust;
        Self {
            editor,
            buffer: Buffer::new(SAMPLE.into()),
        }
    }
}

pub(super) fn show(ui: &mut Ui, state: &mut State) {
    group(ui, "Editor", |ui| {
        let options = &mut state.editor.options;
        samples(ui, |ui| {
            for (name, on) in [
                ("Line numbers", &mut options.line_numbers),
                ("Current line", &mut options.current_line),
                ("Indent guides", &mut options.indent_guides),
                ("Matching brackets", &mut options.match_brackets),
                ("Close pairs", &mut options.close_pairs),
            ] {
                widgets::switch(ui, on, name);
            }
        });
        ui.add_space(12.0);
        style(&mut state.editor);
        let frame = Frame::new()
            .stroke(Stroke::new(1.0, colors().border))
            .corner_radius(theme::CONTROL_RADIUS)
            .inner_margin(1);
        frame.show(ui, |ui| {
            let size = vec2(ui.available_width(), 392.0);
            ui.allocate_ui(size, |ui| {
                let id = Id::unique("gallery-editor");
                state.editor.show(ui, id, &mut state.buffer);
            });
        });
        note(
            ui,
            "Alt and a click add a caret. The arrows left of the numbers fold blocks. Escape leaves the text, so that Tab moves on.",
        );
    });
    group(ui, "In the code", |ui| {
        code(ui, "editor.show(ui, id, &mut buffer).response.changed()");
    });
}
