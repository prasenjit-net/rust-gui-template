//! How the app reports: badges, progress, messages and dialogs.
use super::{group, note, samples};
use crate::{
    app::{
        App, Command,
        notices::{Draft, Severity},
    },
    ui::{theme::colors, widgets},
};
use eframe::egui::{Spinner, Ui};

pub(super) fn show(ui: &mut Ui, app: &App, commands: &mut Vec<Command>) {
    group(ui, "States", |ui| {
        samples(ui, |ui| {
            widgets::badge(ui, "Running", colors().info);
            widgets::badge(ui, "Passed", colors().success);
            widgets::badge(ui, "Slow", colors().warning);
            widgets::badge(ui, "Failed", colors().error);
        });
    });

    group(ui, "Messages", |ui| {
        samples(ui, |ui| {
            let mut offer = |ui: &mut Ui, name: &str, draft: Draft| {
                if ui.button(name).clicked() {
                    commands.push(Command::Post(draft.into()));
                }
            };
            offer(
                ui,
                "Success",
                Draft::new(Severity::Success, "Exported 12 items"),
            );
            offer(
                ui,
                "Offer an action",
                Draft::new(Severity::Info, "A new version is ready")
                    .detail("It is used from the next start on.")
                    .action("Open settings", Command::AskSettings),
            );
            offer(
                ui,
                "Warning",
                Draft::new(Severity::Warning, "The disk is almost full"),
            );
            offer(
                ui,
                "Error",
                Draft::new(Severity::Error, "Could not reach the server")
                    .detail("Check your connection and try again."),
            );
        });
        note(
            ui,
            "Routine results fade from the status line. Warnings and offers pop up for ten seconds, errors until dismissed. The bell and the log keep them.",
        );
    });

    group(ui, "Work in the background", |ui| {
        widgets::row(ui, 28.0, |ui| match &app.task {
            None => {
                if widgets::primary(ui, true, "Start a task").clicked() {
                    commands.push(Command::StartTask);
                }
            }
            Some(task) => {
                ui.add(Spinner::new().size(16.0).color(colors().info));
                ui.label(&task.name);
                widgets::progress(ui, "Task", task.progress, 160.0);
                let cancel = eframe::egui::Button::new("Cancel");
                if ui.add_enabled(!task.cancelling(), cancel).clicked() {
                    commands.push(Command::CancelTask);
                }
            }
        });
        note(
            ui,
            "Slow work runs in app/task.rs, on a thread of its own: the window never waits.",
        );
    });

    group(ui, "Dialogs", |ui| {
        samples(ui, |ui| {
            if ui.button("Settings…").clicked() {
                commands.push(Command::AskSettings);
            }
            if ui.button("About…").clicked() {
                commands.push(Command::AskAbout);
            }
            if ui.button("Quit…").clicked() {
                commands.push(Command::Quit);
            }
        });
        note(
            ui,
            "A dialog is for a decision or for losing work. Deleting an item offers Undo instead.",
        );
    });
}
