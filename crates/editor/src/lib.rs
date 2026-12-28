//! An editor for text and code: several carets, folding, undo, input methods and
//! colors for many languages, in files of up to a few megabytes.
//!
//! Keep one [`Editor`] and one [`Buffer`] for each file. The buffer has the text;
//! the editor has what belongs to the view, and shows itself with
//! [`Editor::show`]. Colors come from the style of the `Ui`.
//!
//! Lines are not wrapped, and text from right to left works only as far as egui
//! supports it.
mod accessibility;
mod commands;
mod cues;
mod folds;
mod geometry;
mod gutter;
mod input;
pub mod text;

pub use geometry::Geometry;
pub use text::{Buffer, Indentation, Selection, syntax::Language};

use egui::{Color32, FontId, Id, Rect, Response, ScrollArea, Sense, Stroke, Ui, pos2, vec2};
use geometry::{Preedit, Projection};
use std::sync::Arc;
use text::Composition;

/// How strong the text color is behind the line of the caret.
pub const CURRENT_LINE_TINT: f32 = 0.06;

/// Space between the line numbers and the text, and above the first line.
const PADDING: egui::Vec2 = vec2(8.0, 6.0);

/// The colors of code. The rest has the color of ordinary text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxColors {
    pub comment: Color32,
    pub string: Color32,
    pub number: Color32,
    pub keyword: Color32,
    pub type_name: Color32,
    pub function: Color32,
    pub property: Color32,
    pub tag: Color32,
}

/// Can be changed at any time. None of it touches the text.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// What screen readers call the editor.
    pub name: String,
    pub language: Language,
    pub font: FontId,
    pub line_height: f32,
    /// None shows code in one color.
    pub syntax: Option<SyntaxColors>,
    pub indentation: Indentation,
    /// Type the second one of two brackets or quotes along with the first.
    pub close_pairs: bool,
    /// Frame the bracket at the caret and the one that belongs to it.
    pub match_brackets: bool,
    pub line_numbers: bool,
    pub current_line: bool,
    pub indent_guides: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            name: "Editor".into(),
            language: Language::Plain,
            font: FontId::monospace(13.0),
            line_height: 20.0,
            syntax: None,
            indentation: Indentation::default(),
            close_pairs: true,
            match_brackets: true,
            line_numbers: true,
            current_line: true,
            indent_guides: true,
        }
    }
}

/// What a projection was made from. While it is the same, so is the result.
#[derive(PartialEq)]
struct Key {
    buffer: u64,
    revision: u64,
    hidden: Vec<std::ops::Range<usize>>,
    preedit: Option<Preedit>,
    language: Language,
    font: FontId,
    line_height: f32,
    syntax: Option<SyntaxColors>,
    color: Color32,
}

/// The view of one text.
#[derive(Default)]
pub struct Editor {
    pub options: Options,
    projection: Option<(Key, Arc<Projection>)>,
    folds: folds::Folds,
    composition: Option<Composition>,
    drag: Option<input::Drag>,
    /// The line where a selection by line numbers began, and the revision.
    line_drag: Option<(std::ops::Range<usize>, u64)>,
    columns: Option<commands::Columns>,
    reveal: Option<usize>,
    dead_key: bool,
}

/// What there is after a frame.
pub struct Shown {
    /// `changed()` after an edit.
    pub response: Response,
    pub geometry: Geometry,
    /// Where text can be seen, without line numbers and scroll bars.
    pub clip: Rect,
}

impl Editor {
    /// Scroll to this place in the next frame, and open the folds around it.
    pub fn reveal(&mut self, byte: usize) {
        self.reveal = Some(byte);
    }

    /// The layout of the text as it is now. Finding it takes longer the longer
    /// the text is, so a frame without input does it once.
    fn geometry(&mut self, ui: &Ui, buffer: &Buffer, origin: egui::Pos2) -> Geometry {
        Geometry::new(ui, self.projection(ui, buffer), origin)
    }

    fn projection(&mut self, ui: &Ui, buffer: &Buffer) -> Arc<Projection> {
        let options = &self.options;
        self.folds.update(buffer, options.language);
        let hidden = self.folds.hidden();
        let color = ui.visuals().text_color();
        let composition = self.composition.as_ref();
        let composition = composition.filter(|composition| {
            composition.is_current(buffer) && !composition.preedit().is_empty()
        });
        let preedit = composition.map(|composition| Preedit {
            replaced: composition.replaced(),
            text: composition.preedit().to_owned(),
        });
        let key = Key {
            buffer: buffer.identity(),
            revision: buffer.revision(),
            hidden,
            preedit,
            language: options.language,
            font: options.font.clone(),
            line_height: options.line_height,
            syntax: options.syntax,
            color,
        };
        if let Some((known, projection)) = &self.projection
            && *known == key
        {
            return projection.clone();
        }
        let (hidden, preedit) = (key.hidden.clone(), key.preedit.clone());
        let new = Projection::new(buffer.text(), hidden, preedit, options, color);
        let new = Arc::new(new);
        self.projection = Some((key, new.clone()));
        new
    }

    /// Fills the space that is left. `id` must stay the same for this editor.
    pub fn show(&mut self, ui: &mut Ui, id: Id, buffer: &mut Buffer) -> Shown {
        ui.scope(|ui| {
            // Floating bars would cover the ends of long lines.
            ui.spacing_mut().scroll.floating = false;
            // All of the text in view is there to be read.
            ui.spacing_mut().scroll.fade.strength = 0.0;
            let bar = ui.visuals().weak_text_color();
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.fg_stroke.color = bar.gamma_multiply(0.35);
            widgets.hovered.fg_stroke.color = bar.gamma_multiply(0.6);
            widgets.active.fg_stroke.color = bar.gamma_multiply(0.8);
            ScrollArea::both()
                .id_salt(id.with("scroll"))
                .animated(false)
                .auto_shrink(false)
                .show_viewport(ui, |ui, _| self.contents(ui, id, buffer))
                .inner
        })
        .inner
    }

    fn contents(&mut self, ui: &mut Ui, id: Id, buffer: &mut Buffer) -> Shown {
        let view = ui.clip_rect();
        let start = ui.max_rect().min;
        self.folds.update(buffer, self.options.language);
        self.open_folds_at_carets(buffer);
        if let Some(byte) = self.reveal {
            self.folds.reveal(buffer.text(), [byte]);
        }

        // Input first, on the layout that the user saw.
        let origin = |gutter: f32| start + vec2(gutter, 0.0) + PADDING;
        let lines = self.projection(ui, buffer).line_count();
        let gutter = self.gutter_width(ui, lines);
        let clip = view.with_min_x((view.left() + gutter).min(view.right()));
        let mut response = ui
            .interact(clip, id, Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::Text);
        let selections = buffer.selections().clone();
        let composing = self.composition.is_some();
        if self.handle_input(ui, &response, clip, origin(gutter), buffer) {
            response.mark_changed();
        }
        self.folds.update(buffer, self.options.language);
        self.open_folds_at_carets(buffer);
        let moved = response.changed()
            || selections != *buffer.selections()
            || composing != self.composition.is_some();

        let lines = self.projection(ui, buffer).line_count();
        let gutter = self.gutter_width(ui, lines);
        let geometry = self.geometry(ui, buffer, origin(gutter));
        // Room for the caret behind the longest line and below the last one.
        let size = geometry.size() + vec2(gutter, 0.0) + PADDING * 2.0;
        ui.allocate_space(size.max(view.size()));

        self.paint(ui, &geometry, buffer, clip, &response);
        accessibility::publish(ui, &response, &geometry, buffer, &self.options.name);

        let margin = vec2(PADDING.x, PADDING.y);
        let scroll_to = |caret: Rect| {
            // What is left of the text is covered by the line numbers.
            let mut target = caret.expand2(margin);
            target.min.x -= gutter;
            ui.scroll_to_rect(target, None);
        };
        if let Some(byte) = self.reveal.take() {
            scroll_to(geometry.caret(text::snap_back(buffer.text(), byte)));
        } else if moved {
            let caret = geometry.caret(buffer.selections().primary().head);
            scroll_to(geometry.preedit().map_or(caret, |(_, end)| end));
        }
        if response.has_focus() && ui.is_enabled() {
            self.keep_keyboard(ui, &response, &geometry, buffer, clip);
        }
        let place = Rect::from_min_max(view.min, pos2(clip.left(), view.bottom()));
        self.gutter(ui, id, place, &geometry, buffer);
        Shown {
            response,
            geometry,
            clip,
        }
    }

    fn open_folds_at_carets(&mut self, buffer: &Buffer) {
        let selections = buffer.selections().all().iter();
        let places = selections.flat_map(|selection| [selection.anchor, selection.head]);
        self.folds.reveal(buffer.text(), places);
    }

    fn paint(
        &self,
        ui: &Ui,
        geometry: &Geometry,
        buffer: &Buffer,
        clip: Rect,
        response: &Response,
    ) {
        let painter = ui.painter().with_clip_rect(clip);
        let visuals = ui.visuals();
        let focused = response.has_focus();
        let set = buffer.selections();
        let composing = geometry.preedit();
        // The composed text stands in for what the primary one selects.
        let visible = |index: usize| composing.is_none() || index != set.primary_index();

        if self.options.current_line && focused {
            let band = visuals.text_color().gamma_multiply(CURRENT_LINE_TINT);
            for row in self.caret_rows(geometry, buffer) {
                let row = Rect::from_x_y_ranges(clip.x_range(), geometry.row(row).y_range());
                painter.rect_filled(row, 0.0, band);
            }
        }
        if self.options.indent_guides {
            self.paint_guides(ui, &painter, geometry, buffer, clip, focused);
        }
        for (index, selection) in set.all().iter().enumerate() {
            if visible(index) {
                for rect in geometry.ranges(selection.range(), clip) {
                    painter.rect_filled(rect, 0.0, visuals.selection.bg_fill);
                }
            }
        }
        let text = geometry.galley().clone();
        painter.galley(geometry.origin, text, visuals.text_color());

        if self.options.match_brackets && focused && composing.is_none() {
            let caret = set.primary();
            let code = |byte| geometry.is_code(byte);
            if caret.range().is_empty()
                && let Some((one, other)) = text::matching_brackets(buffer.text(), caret.head, code)
            {
                let frame = Stroke::new(1.0, visuals.weak_text_color());
                for rect in [one, other]
                    .into_iter()
                    .flat_map(|bracket| geometry.ranges(bracket, clip))
                {
                    painter.rect_stroke(rect, 2.0, frame, egui::StrokeKind::Inside);
                }
            }
        }
        if focused && ui.is_enabled() {
            let color = visuals.text_cursor.stroke.color;
            for (index, selection) in set.all().iter().enumerate() {
                if visible(index) {
                    let primary = index == set.primary_index();
                    let width = if primary { 2.0 } else { 1.0 };
                    let caret = geometry.caret(selection.head);
                    painter.vline(caret.left(), caret.y_range(), Stroke::new(width, color));
                }
            }
            if let Some((start, end)) = composing {
                let underline = Stroke::new(1.0, color);
                painter.hline(start.left()..=end.left(), end.bottom() - 1.0, underline);
                painter.vline(end.left(), end.y_range(), Stroke::new(2.0, color));
            }
        }
    }

    /// The rows with a caret, but not those where something is selected.
    fn caret_rows(
        &self,
        geometry: &Geometry,
        buffer: &Buffer,
    ) -> std::collections::BTreeSet<usize> {
        let selections = buffer.selections().all().iter();
        let carets = selections.filter(|selection| selection.range().is_empty());
        carets.map(|caret| geometry.row_of(caret.head)).collect()
    }

    /// Thin lines that show how deep the text is indented; the one around the
    /// caret is stronger.
    fn paint_guides(
        &self,
        ui: &Ui,
        painter: &egui::Painter,
        geometry: &Geometry,
        buffer: &Buffer,
        clip: Rect,
        focused: bool,
    ) {
        let width = self
            .options
            .indentation
            .effective(buffer.text())
            .width
            .max(1);
        let level = |row: usize| cues::level_of(geometry.row_text(row), width);
        let visible = geometry.rows_in(clip);
        // Measured on an indented row, so that it fits the font and tabs.
        let step = visible.clone().find_map(|row| {
            let text = geometry.row_text(row);
            let columns = cues::leading_columns(text, width).filter(|columns| *columns > 0)?;
            let characters = text.chars().take_while(|letter| letter.is_whitespace());
            let indented = geometry.row_width(row, characters.count());
            Some(indented / columns as f32 * width as f32)
        });
        let Some(step) = step.filter(|step| *step > 1.0) else {
            return;
        };
        let rows = geometry.row_count();
        let caret = geometry.row_of(buffer.selections().primary().head);
        let block = cues::enclosing_block(&level, rows, caret).filter(|_| focused);
        let color = ui.visuals().text_color();
        for row in visible {
            for guide in 0..cues::resolved_level(&level, rows, row) {
                let around = block
                    .as_ref()
                    .is_some_and(|(index, rows)| *index == guide && rows.contains(&row));
                let color = color.gamma_multiply(if around { 0.38 } else { 0.14 });
                let x = (geometry.origin.x + guide as f32 * step).round() + 0.5;
                painter.vline(x, geometry.row(row).y_range(), Stroke::new(1.0, color));
            }
        }
    }

    /// Tab, arrows and Escape are for the editor, and input methods show their
    /// suggestions at the caret.
    fn keep_keyboard(
        &self,
        ui: &Ui,
        response: &Response,
        geometry: &Geometry,
        buffer: &Buffer,
        clip: Rect,
    ) {
        let filter = egui::EventFilter {
            tab: true,
            horizontal_arrows: true,
            vertical_arrows: true,
            escape: true,
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        let caret = geometry.caret(buffer.selections().primary().head);
        let caret = geometry.preedit().map_or(caret, |(_, end)| end);
        let layer = ui.ctx().layer_transform_to_global(ui.layer_id());
        let layer = layer.unwrap_or_default();
        ui.output_mut(|output| {
            output.mutable_text_under_cursor = response.hovered();
            output.ime = Some(egui::output::IMEOutput {
                purpose: egui::IMEPurpose::Normal,
                rect: layer * clip,
                cursor_rect: layer * caret,
                should_interrupt_composition: false,
            });
        });
    }
}

#[cfg(test)]
mod tests;
