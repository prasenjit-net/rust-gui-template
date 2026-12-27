//! The pane at the right: the selected item in full.
use super::{icons::Icon, theme::colors, widgets};
use crate::app::{App, Command};
use eframe::egui::{Margin, RichText, ScrollArea, Ui};
use starter_core::Priority;

pub(crate) fn show(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    widgets::panel_header(ui, "Details", |ui| {
        if widgets::small_icon(ui, Icon::Cross, "Close details").clicked() {
            commands.push(Command::ToggleDetails);
        }
    });
    let item = app
        .selected
        .and_then(|id| app.document.content.item_mut(id));
    let Some(item) = item else {
        let text = "Click an item in the checklist to see and edit it here.";
        widgets::empty(ui, "Nothing selected", text, |_| ());
        return;
    };
    let label = |ui: &mut Ui, text: &str| {
        ui.add_space(12.0);
        ui.label(RichText::new(text).small().color(colors().muted));
        ui.add_space(4.0);
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let margin = Margin::symmetric(13, 0);
        eframe::egui::Frame::new()
            .inner_margin(margin)
            .show(ui, |ui| {
                // The fields belong to the item: another one must not get their caret.
                ui.push_id(item.id, |ui| {
                    label(ui, "Title");
                    widgets::field(ui, "Title", &mut item.title, "What is to be done");
                    label(ui, "Priority");
                    let options = Priority::ALL.map(|priority| (priority, priority.name()));
                    widgets::segmented(ui, &mut item.priority, &options);
                    label(ui, "Note");
                    widgets::text_area(ui, "Note", &mut item.note, "Anything worth knowing");
                    ui.add_space(12.0);
                    widgets::switch(ui, &mut item.done, "Done");
                    ui.add_space(12.0);
                    if ui.button("Delete").clicked() {
                        commands.push(Command::Delete(item.id));
                    }
                });
            });
    });
}
