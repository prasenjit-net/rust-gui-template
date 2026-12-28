//! The palette, the type scale and the icons.
use super::{code, group, note, samples};
use crate::ui::{
    icons::{self, Icon},
    theme::{self, colors},
    widgets,
};
use eframe::egui::{
    Align2, Color32, RichText, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

pub(super) fn show(ui: &mut Ui) {
    let colors = colors();
    group(ui, "Surfaces", |ui| {
        swatches(
            ui,
            &[
                ("canvas", colors.canvas),
                ("pane", colors.pane),
                ("raise", colors.raise),
                ("over", colors.over),
                ("active", colors.active),
                ("selection", colors.selection),
            ],
        );
        note(ui, "Each surface is one step above the one behind it.");
    });
    group(ui, "Text and marks", |ui| {
        swatches(
            ui,
            &[
                ("text", colors.text),
                ("muted", colors.muted),
                ("disabled", colors.disabled),
                ("lamp", colors.lamp),
                ("lamp_line", colors.lamp_line),
                ("accent", colors.accent),
                ("info", colors.info),
                ("success", colors.success),
                ("warning", colors.warning),
                ("error", colors.error),
                ("danger", colors.danger),
            ],
        );
        note(
            ui,
            "Yellow marks where you are and what waits for you. Blue marks what you can do or what is running.",
        );
    });
    group(ui, "Code", |ui| {
        let syntax = colors.syntax;
        swatches(
            ui,
            &[
                ("comment", syntax.comment),
                ("string", syntax.string),
                ("number", syntax.number),
                ("keyword", syntax.keyword),
                ("type_name", syntax.type_name),
                ("function", syntax.function),
                ("property", syntax.property),
                ("tag", syntax.tag),
            ],
        );
    });
    group(ui, "Type", |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for (font, name) in [
            (
                theme::semibold(theme::HEADING),
                "semibold(HEADING): title of a page",
            ),
            (
                theme::semibold(theme::TITLE),
                "semibold(TITLE): title of a group or dialog",
            ),
            (
                theme::medium(theme::BODY),
                "medium(BODY): names of controls",
            ),
            (theme::sans(theme::BODY), "sans(BODY): everything else"),
            (
                theme::sans(theme::SMALL),
                "sans(SMALL): remarks and explanations",
            ),
        ] {
            ui.label(RichText::new(name).font(font));
        }
        code(ui, "mono(12.5): code, keys and numbers in columns");
    });
    group(ui, "Icons", |ui| {
        samples(ui, |ui| {
            for icon in Icon::ALL {
                let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                let name = format!("{icon:?}");
                response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &name));
                if response.hovered() {
                    let fill = colors.control_hover;
                    ui.painter().rect_filled(rect, theme::ROW_RADIUS, fill);
                }
                icons::paint(ui.painter(), rect.center(), 18.0, icon, colors.text);
                response.on_hover_text(name);
            }
        });
    });
}

fn swatches(ui: &mut Ui, swatches: &[(&str, Color32)]) {
    samples(ui, |ui| {
        for (name, color) in swatches {
            let (rect, _) = ui.allocate_exact_size(vec2(84.0, 62.0), Sense::hover());
            let edge = Stroke::new(1.0, colors().border);
            let radius = theme::CONTROL_RADIUS;
            let patch = rect.with_max_y(rect.top() + 40.0);
            ui.painter()
                .rect(patch, radius, *color, edge, StrokeKind::Inside);
            let at = rect.left_bottom();
            let font = theme::sans(theme::SMALL);
            let ink = colors().muted;
            widgets::line(ui, at, Align2::LEFT_BOTTOM, name, font, ink, 84.0);
        }
    });
}
