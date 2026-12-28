//! The status line: the document at the left, then the last result while it is
//! new, and what is running at the right.
use super::{
    icons::{self, Icon},
    notices::{icon, severity_color},
    theme::{self, colors},
    widgets,
};
use crate::app::{App, Command, Page, files::TextFile, notices::Severity};
use eframe::egui::{
    Align, Align2, Layout, Response, Role, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use starter_editor::text::line_column;
use std::path::Path;

pub(crate) fn show(ui: &mut Ui, app: &App, commands: &mut Vec<Command>) {
    let rect = ui.max_rect().shrink2(vec2(8.0, 0.0));
    let builder = UiBuilder::new()
        .max_rect(rect)
        .layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(builder, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if let Some(file) = app.active_file() {
            text_facts(ui, file);
        } else {
            let progress = app.document.content.progress();
            let text = format!("{} of {} done", progress.done, progress.total);
            if entry(ui, Icon::Check, &text, &text)
                .on_hover_text(place(app.document.path.as_deref()))
                .clicked()
            {
                commands.push(Command::Show(Page::Checklist));
            }
        }
        widgets::rest(ui, |ui| {
            let (sun, name) = match theme::current() {
                theme::Theme::Day => (Icon::Sun, "Light"),
                theme::Theme::Night => (Icon::Moon, "Dark"),
                theme::Theme::Contrast => (Icon::Moon, "High contrast"),
            };
            if entry(ui, sun, name, "Switch theme").clicked() {
                commands.push(Command::SwitchTheme);
            }
            if let Some(task) = &app.task {
                if widgets::small_icon(ui, Icon::Cross, "Cancel the task").clicked() {
                    commands.push(Command::CancelTask);
                }
                widgets::progress(ui, &task.name, task.progress, 90.0);
                ui.add_space(8.0);
                message(ui, &task.name, colors().info, None);
            } else {
                last_result(ui, app);
            }
        });
    });
}

fn place(path: Option<&Path>) -> String {
    path.map_or("Not saved yet".into(), |path| path.display().to_string())
}

/// Where the caret is, how much is selected, and what kind of text it is.
fn text_facts(ui: &mut Ui, file: &TextFile) {
    let (text, selections) = (file.buffer.text(), file.buffer.selections());
    let primary = selections.primary();
    let (line, column) = line_column(text, primary.head);
    let mut facts = vec![format!("Line {line}, column {column}")];
    let count = selections.all().len();
    if count > 1 {
        facts.push(format!("{count} carets"));
    } else if !primary.range().is_empty() {
        let selected = text[primary.range()].chars().count();
        facts.push(format!("{selected} selected"));
    }
    facts.push(file.editor.options.language.name().into());
    ui.add_space(6.0);
    for fact in facts {
        let font = theme::sans(12.0);
        let width = widgets::text_width(ui, &fact, font.clone()) + 1.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width + 14.0, 22.0), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &fact));
        let align = Align2::LEFT_CENTER;
        let at = rect.left_center();
        widgets::line(ui, at, align, &fact, font, colors().muted, width);
        response.on_hover_text(place(file.path.as_deref()));
    }
}

/// Fades by itself; what needs attention is a toast instead.
fn last_result(ui: &mut Ui, app: &App) {
    let now = ui.input(|input| input.time);
    let Some((notice, opacity)) = app.notices.status(now) else {
        return;
    };
    let opacity = if theme::motion(1.0) > 0.0 {
        opacity
    } else {
        1.0
    };
    ui.multiply_opacity(opacity);
    let icon = (notice.severity != Severity::Info).then(|| icon(notice.severity));
    message(ui, &notice.text, severity_color(notice.severity), icon);
}

/// A text at the right end of the space that is left.
fn message(ui: &mut Ui, text: &str, color: eframe::egui::Color32, icon: Option<Icon>) {
    let font = theme::sans(12.0);
    let room = (ui.available_width() - 30.0).max(0.0);
    let width = widgets::text_width(ui, text, font.clone()).min(room);
    let (rect, response) = ui.allocate_exact_size(vec2(width + 22.0, 20.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Status, true, text));
    let center = rect.center().y;
    if let Some(icon) = icon {
        let at = pos2(rect.left() + 8.0, center);
        icons::paint(ui.painter(), at, 13.0, icon, color);
    }
    let at = pos2(rect.left() + 20.0, center);
    let align = Align2::LEFT_CENTER;
    widgets::line(ui, at, align, text, font, colors().muted, width + 1.0);
}

fn entry(ui: &mut Ui, icon: Icon, text: &str, name: &str) -> Response {
    let font = theme::sans(12.0);
    let width = 32.0 + widgets::text_width(ui, text, font.clone());
    let (rect, response) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let lit = response.hovered() || response.has_focus();
    if lit {
        let fill = colors().control_hover;
        ui.painter().rect_filled(rect, theme::ROW_RADIUS, fill);
    }
    let color = if lit { colors().text } else { colors().muted };
    let at = pos2(rect.left() + 14.0, rect.center().y);
    icons::paint(ui.painter(), at, 13.0, icon, color);
    let at = pos2(rect.left() + 25.0, rect.center().y);
    widgets::line(ui, at, Align2::LEFT_CENTER, text, font, color, width);
    response
}
