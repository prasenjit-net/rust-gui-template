//! The pane at the bottom: everything the app has reported so far.
use super::{
    icons::{self, Icon},
    notices::{icon, severity_color},
    theme::{self, colors},
    widgets,
};
use crate::app::{App, Command};
use eframe::egui::{Align2, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2, vec2};

const ROW: f32 = 22.0;

pub(crate) fn show(ui: &mut Ui, app: &App, commands: &mut Vec<Command>) {
    widgets::panel_header(ui, "Log", |ui| {
        if widgets::small_icon(ui, Icon::Cross, "Close log").clicked() {
            commands.push(Command::ToggleLog);
        }
        if widgets::small_icon(ui, Icon::Trash, "Clear log").clicked() {
            commands.push(Command::ClearNotices);
        }
    });
    let history = app.notices.history();
    if history.is_empty() {
        widgets::empty(
            ui,
            "Nothing yet",
            "Results and errors are kept here.",
            |_| (),
        );
        return;
    }
    // Only the visible rows are drawn, so this stays fast however long it gets.
    ScrollArea::vertical()
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show_rows(ui, ROW, history.len(), |ui, range| {
            for notice in &history[range] {
                let size = vec2(ui.available_width(), ROW);
                let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
                response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &notice.text));
                let center = rect.center().y;
                let seconds = notice.time as u64;
                let time = format!("{}:{:02}", seconds / 60, seconds % 60);
                let at = pos2(rect.left() + 52.0, center);
                let align = Align2::RIGHT_CENTER;
                let muted = colors().muted;
                widgets::line(ui, at, align, &time, theme::mono(11.0), muted, 50.0);
                let color = severity_color(notice.severity);
                let at = pos2(rect.left() + 68.0, center);
                icons::paint(ui.painter(), at, 13.0, icon(notice.severity), color);
                let mut text = notice.text.clone();
                if !notice.detail.is_empty() {
                    text = format!("{text}: {}", notice.detail);
                }
                if notice.count > 1 {
                    text = format!("{text} (×{})", notice.count);
                }
                let at = pos2(rect.left() + 82.0, center);
                let width = rect.right() - at.x - 10.0;
                let align = Align2::LEFT_CENTER;
                widgets::line(
                    ui,
                    at,
                    align,
                    &text,
                    theme::mono(12.0),
                    colors().text,
                    width,
                );
            }
        });
}
