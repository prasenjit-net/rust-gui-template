//! Line numbers at the left. Clicking them selects lines, and the arrows next to
//! them fold.
use crate::{Editor, Geometry, input::line_with_break, text::Buffer, text::Selection};
use egui::{
    Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, text::LayoutJob,
    vec2,
};

/// Room for the arrows, left of the numbers.
const FOLD_WIDTH: f32 = 20.0;

impl Editor {
    pub(crate) fn gutter_width(&self, ui: &Ui, lines: usize) -> f32 {
        if !self.options.line_numbers {
            return FOLD_WIDTH;
        }
        // At least three digits, so that the text does not move all the time.
        let digits = lines.to_string().len().max(3);
        let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&self.options.font, '0'));
        FOLD_WIDTH + (digits as f32 * digit).ceil() + 6.0
    }

    pub(crate) fn gutter(
        &mut self,
        ui: &Ui,
        id: Id,
        rect: Rect,
        geometry: &Geometry,
        buffer: &mut Buffer,
    ) {
        let response = ui.interact(rect, id.with("gutter"), Sense::click_and_drag());
        let pointer = ui.input(|input| input.pointer.interact_pos());
        let row_at = |pointer: Pos2| {
            let row = geometry.row_at(pointer.y);
            geometry
                .row(row)
                .y_range()
                .contains(pointer.y)
                .then_some(row)
        };
        let fold = pointer
            .filter(|pointer| response.hovered() && pointer.x < rect.left() + FOLD_WIDTH)
            .and_then(row_at)
            .map(|row| geometry.line_of_row(row) - 1)
            .filter(|line| self.folds.begins_at(*line));

        self.paint_gutter(ui, rect, geometry, buffer, fold);
        if let Some(line) = fold {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if response.clicked() {
                self.folds.toggle(line, buffer);
                ui.memory_mut(|memory| memory.request_focus(id));
                ui.ctx().request_repaint();
                return;
            }
        }
        if ui.is_enabled() && ui.input(|input| input.focused) {
            self.select_lines(ui, id, rect, &response, fold.is_some(), geometry, buffer);
        } else {
            self.line_drag = None;
        }
    }

    fn paint_gutter(
        &self,
        ui: &Ui,
        rect: Rect,
        geometry: &Geometry,
        buffer: &Buffer,
        hovered: Option<usize>,
    ) {
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let (text, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
        let carets = self.caret_rows(geometry, buffer);
        for index in geometry.rows_in(rect) {
            let row = geometry.row(index);
            let line = geometry.line_of_row(index) - 1;
            if self.options.line_numbers {
                // With the height of the line, to stand on the same level as its text.
                let format = egui::TextFormat {
                    line_height: Some(self.options.line_height),
                    ..egui::TextFormat::simple(
                        self.options.font.clone(),
                        if carets.contains(&index) { text } else { weak },
                    )
                };
                let number = LayoutJob::single_section((line + 1).to_string(), format);
                let number = ui.fonts_mut(|fonts| fonts.layout_job(number));
                let left = rect.right() - 6.0 - number.size().x;
                painter.galley(pos2(left, row.top()), number, text);
            }
            let folded = self.folds.is_folded(line);
            if folded || hovered == Some(line) {
                let center = pos2(rect.left() + FOLD_WIDTH / 2.0, row.center().y);
                arrow(&painter, center, !folded, weak);
            }
            if folded {
                let end = pos2(row.right() + 6.0, row.center().y);
                let font = FontId::proportional(self.options.font.size);
                let text = ui
                    .painter()
                    .with_clip_rect(ui.clip_rect().with_min_x(rect.right()));
                text.text(end, Align2::LEFT_CENTER, "…", font, weak);
            }
        }
    }

    #[allow(clippy::too_many_arguments, reason = "all of it is needed once")]
    fn select_lines(
        &mut self,
        ui: &Ui,
        id: Id,
        rect: Rect,
        response: &egui::Response,
        on_fold: bool,
        geometry: &Geometry,
        buffer: &mut Buffer,
    ) {
        let pressed =
            response.contains_pointer() && ui.input(|input| input.pointer.primary_pressed());
        let started = pressed && !on_fold;
        let stale = |(_, revision): &mut (_, u64)| *revision != buffer.revision();
        if !started
            && (!response.is_pointer_button_down_on() || self.line_drag.take_if(stale).is_some())
        {
            self.line_drag = None;
            return;
        }
        let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) else {
            return;
        };
        let y = pointer.y.clamp(rect.top(), rect.bottom());
        let byte = geometry.byte_at(pos2(geometry.origin.x, y));
        let current = line_with_break(buffer.text(), byte);
        if started {
            let mut anchor = current.clone();
            if ui.input(|input| input.modifiers.shift) {
                let from = buffer.selections().primary().anchor;
                anchor = line_with_break(buffer.text(), from);
            }
            self.line_drag = Some((anchor, buffer.revision()));
        }
        let Some((anchor, _)) = &self.line_drag else {
            return;
        };
        let selection = if current.start < anchor.start {
            Selection {
                anchor: anchor.end,
                head: current.start,
            }
        } else {
            Selection {
                anchor: anchor.start,
                head: current.end,
            }
        };
        self.composition = None;
        buffer
            .set_selections(vec![selection], 0)
            .expect("lines begin between characters");
        ui.memory_mut(|memory| memory.request_focus(id));
        if !rect.y_range().contains(pointer.y) {
            // Go on for as long as the pointer is held outside.
            let line = self.options.line_height;
            let delta = if pointer.y < rect.top() { line } else { -line };
            ui.scroll_with_delta_animation(vec2(0.0, delta), egui::style::ScrollAnimation::none());
        }
        ui.ctx().request_repaint();
    }
}

/// Down while the lines can be seen, else to the right.
fn arrow(painter: &egui::Painter, center: Pos2, open: bool, color: Color32) {
    let points = [vec2(-1.7, -3.2), vec2(1.7, 0.0), vec2(-1.7, 3.2)];
    let points = points.map(|point| center + if open { vec2(point.y, point.x) } else { point });
    painter.line(points.to_vec(), Stroke::new(1.3, color));
}
