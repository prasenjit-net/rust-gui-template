//! Charts drawn with the theme's colors: lines over a common axis, and bars.
use super::{
    theme::{self, colors},
    widgets,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Role, Sense, Shape, Stroke,
    Tooltip, Ui, WidgetInfo, pos2, vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// A line over a tinted area, for the one that matters most.
    Area,
    Line,
    /// For a limit, or for what was before.
    Dashed,
}

pub(crate) struct Series {
    pub(crate) name: &'static str,
    pub(crate) color: Color32,
    pub(crate) look: Look,
    /// One for each entry of [`LineChart::names`].
    pub(crate) values: Vec<f32>,
}

pub(crate) struct LineChart<'a> {
    pub(crate) name: &'a str,
    pub(crate) height: f32,
    /// What each point is, such as a day.
    pub(crate) names: &'a [String],
    pub(crate) series: &'a [Series],
    pub(crate) unit: &'a str,
}

/// Space for the scale at the left and the names below.
const LEFT: f32 = 44.0;
const FOOT: f32 = 22.0;

/// A round number that is not below `highest`, and the step between lines.
fn scale(highest: f32, count: usize) -> (f32, f32) {
    if highest <= 0.0 {
        return (1.0, 1.0);
    }
    let rough = highest / count as f32;
    let magnitude = 10_f32.powf(rough.log10().floor());
    let steps = [1.0, 2.0, 2.5, 5.0, 10.0].map(|step| step * magnitude);
    let step = steps.into_iter().find(|step| *step >= rough * 0.999);
    let step = step.unwrap_or(rough);
    ((highest / step - 0.001).ceil() * step, step)
}

fn amount(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Lines across the plot with their values. Returns where a value lies.
fn grid(painter: &Painter, plot: Rect, highest: f32) -> impl Fn(f32) -> f32 + use<> {
    let (top, step) = scale(highest, 4);
    let y = move |value: f32| plot.bottom() - plot.height() * (value / top).clamp(0.0, 1.0);
    for index in 0..=(top / step).round() as usize {
        let value = index as f32 * step;
        let stroke = Stroke::new(1.0, colors().border);
        painter.hline(plot.x_range(), y(value).round() - 0.5, stroke);
        let at = pos2(plot.left() - 8.0, y(value));
        let font = theme::sans(11.0);
        let color = colors().muted;
        painter.text(at, Align2::RIGHT_CENTER, amount(value), font, color);
    }
    y
}

impl LineChart<'_> {
    pub(crate) fn show(&self, ui: &mut Ui) {
        let size = vec2(ui.available_width(), self.height);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, self.summary()));
        let plot = Rect::from_min_max(
            pos2(rect.left() + LEFT, rect.top() + 8.0),
            pos2(rect.right() - 8.0, rect.bottom() - FOOT),
        );
        let painter = ui.painter_at(rect);
        let values = self.series.iter().flat_map(|series| &series.values);
        let y = grid(&painter, plot, values.copied().fold(0.0, f32::max));
        let last = self.names.len().saturating_sub(1).max(1) as f32;
        let x = |index: usize| egui::lerp(plot.x_range(), index as f32 / last);

        // As many names as fit next to each other.
        let every = (self.names.len() as f32 * 54.0 / plot.width())
            .ceil()
            .max(1.0) as usize;
        for (index, name) in self.names.iter().enumerate().step_by(every) {
            let at = pos2(x(index), plot.bottom() + 6.0);
            let align = if index == 0 {
                Align2::LEFT_TOP
            } else if at.x > plot.right() - 16.0 {
                Align2::RIGHT_TOP
            } else {
                Align2::CENTER_TOP
            };
            painter.text(at, align, name, theme::sans(11.0), colors().muted);
        }
        for series in self.series {
            let points = series.values.iter().enumerate();
            let points: Vec<_> = points
                .map(|(index, value)| pos2(x(index), y(*value)))
                .collect();
            draw(&painter, &points, series, plot.bottom());
        }

        let Some(pointer) = response.hover_pos() else {
            return;
        };
        let share = egui::remap_clamp(pointer.x, plot.x_range(), 0.0..=last);
        let index = share.round() as usize;
        let Some(name) = self.names.get(index) else {
            return;
        };
        let line = Stroke::new(1.0, colors().float_border);
        painter.vline(x(index), plot.y_range(), line);
        for series in self.series {
            if let Some(value) = series.values.get(index) {
                let center = pos2(x(index), y(*value));
                painter.circle_filled(center, 5.0, colors().pane);
                painter.circle_filled(center, 3.5, series.color);
            }
        }
        // At once: people move along a chart to read it.
        Tooltip::for_widget(&response).at_pointer().show(|ui| {
            ui.label(name);
            for series in self.series {
                if let Some(value) = series.values.get(index) {
                    let text = format!("{}  {} {}", series.name, amount(*value), self.unit);
                    ui.colored_label(series.color, text);
                }
            }
        });
    }

    /// The chart in words.
    fn summary(&self) -> String {
        let series = self.series.iter().map(|series| {
            let highest = series.values.iter().copied().fold(0.0, f32::max);
            format!("{} up to {} {}", series.name, amount(highest), self.unit)
        });
        let series: Vec<_> = series.collect();
        format!("{}: {}", self.name, series.join(", "))
    }
}

fn draw(painter: &Painter, points: &[Pos2], series: &Series, bottom: f32) {
    if series.look == Look::Area {
        let top = series.color.gamma_multiply(0.24);
        let foot = series.color.gamma_multiply(0.02);
        let mut mesh = Mesh::default();
        for (index, point) in points.iter().enumerate() {
            mesh.colored_vertex(*point, top);
            mesh.colored_vertex(pos2(point.x, bottom), foot);
            if index > 0 {
                let last = 2 * index as u32;
                mesh.add_triangle(last - 2, last - 1, last);
                mesh.add_triangle(last - 1, last, last + 1);
            }
        }
        painter.add(Shape::mesh(mesh));
    }
    if series.look == Look::Dashed {
        let stroke = Stroke::new(1.3, series.color);
        painter.extend(Shape::dashed_line(points, stroke, 4.0, 4.0));
    } else {
        let stroke = Stroke::new(2.0, series.color);
        painter.add(Shape::line(points.to_vec(), stroke));
    }
}

/// What the lines mean, for the end of a heading.
pub(crate) fn legend(ui: &mut Ui, series: &[Series]) {
    ui.spacing_mut().item_spacing.x = 14.0;
    for series in series {
        let font = theme::sans(12.0);
        let width = widgets::text_width(ui, series.name, font.clone());
        let (rect, response) = ui.allocate_exact_size(vec2(width + 20.0, 20.0), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, series.name));
        let left = rect.left_center();
        let ends = [left, left + vec2(13.0, 0.0)];
        draw(
            ui.painter(),
            &ends,
            &Series {
                look: legend_look(series.look),
                values: Vec::new(),
                ..*series
            },
            0.0,
        );
        let at = left + vec2(20.0, 0.0);
        let align = Align2::LEFT_CENTER;
        widgets::line(
            ui,
            at,
            align,
            series.name,
            font,
            colors().muted,
            width + 1.0,
        );
    }
}

fn legend_look(look: Look) -> Look {
    match look {
        Look::Area => Look::Line,
        look => look,
    }
}

/// Amounts to compare, one bar for each name.
pub(crate) fn bars(ui: &mut Ui, name: &str, height: f32, values: &[(&str, f32)]) {
    let size = vec2(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let words: Vec<_> = values
        .iter()
        .map(|(name, value)| format!("{name} {}", amount(*value)))
        .collect();
    let summary = format!("{name}: {}", words.join(", "));
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &summary));
    let plot = Rect::from_min_max(
        pos2(rect.left() + LEFT, rect.top() + 8.0),
        pos2(rect.right() - 8.0, rect.bottom() - FOOT),
    );
    let painter = ui.painter_at(rect);
    let highest = values.iter().map(|(_, value)| *value).fold(0.0, f32::max);
    let y = grid(&painter, plot, highest);
    let column = plot.width() / values.len().max(1) as f32;
    let mut under = None;
    for (index, (name, value)) in values.iter().enumerate() {
        let center = plot.left() + column * (index as f32 + 0.5);
        let half = (column * 0.32).min(26.0);
        let bar = Rect::from_x_y_ranges(center - half..=center + half, y(*value)..=plot.bottom());
        let lit = response
            .hover_pos()
            .is_some_and(|pointer| (pointer.x - center).abs() < column / 2.0);
        if lit {
            under = Some(format!("{name}: {}", amount(*value)));
        }
        let corners = CornerRadius {
            nw: 3,
            ne: 3,
            ..CornerRadius::ZERO
        };
        let color = colors().series[0].gamma_multiply(if lit { 1.0 } else { 0.82 });
        painter.rect_filled(bar, corners, color);
        let at = pos2(center, plot.bottom() + 6.0);
        let font = theme::sans(11.0);
        painter.text(at, Align2::CENTER_TOP, name, font, colors().muted);
    }
    if let Some(text) = under {
        Tooltip::for_widget(&response)
            .at_pointer()
            .show(|ui| ui.label(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_end_at_round_numbers() {
        for (highest, expected) in [
            (0.0, (1.0, 1.0)),
            (0.7, (0.8, 0.2)),
            (87.0, (100.0, 25.0)),
            (412.0, (600.0, 200.0)),
        ] {
            let (top, step) = scale(highest, 4);
            let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
            let fits = close(top, expected.0) && close(step, expected.1);
            assert!(fits, "{highest}: {top} {step}");
        }
        assert_eq!(
            [0.0, 0.25, 2.5, 100.0].map(amount),
            ["0", "0.25", "2.5", "100"]
        );
    }
}
