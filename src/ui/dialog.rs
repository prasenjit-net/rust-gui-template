//! Questions that must be answered before going on, and the settings.
use super::{
    icons,
    theme::{self, colors},
    widgets,
};
use crate::{
    APP_NAME,
    app::{App, Command, Dialog, Next},
    settings::{Settings, TextSize, ThemeChoice},
};
use eframe::egui::{Align, Context, Id, Key, Layout, Modal, RichText, ScrollArea, Sense, Ui, vec2};

pub(crate) fn show(app: &mut App, ctx: &Context, commands: &mut Vec<Command>) {
    let settings = app.settings;
    let at_risk = match &app.dialog {
        Some(Dialog::Unsaved(next)) => app.at_risk(next),
        _ => Vec::new(),
    };
    let at_risk: Vec<_> = at_risk.into_iter().map(|page| app.name(page)).collect();
    let Some(dialog) = &mut app.dialog else {
        return;
    };
    let modal = Modal::new(Id::unique("dialog"))
        .backdrop_color(theme::scrim())
        .frame(theme::floating(20))
        .show(ctx, |ui| {
            let wide = matches!(dialog, Dialog::Settings);
            let width = if wide { 560.0 } else { 380.0 };
            ui.set_width(f32::min(width, ctx.content_rect().width() - 60.0));
            // Fields have the color of the dialog; give them that of a pane.
            ui.visuals_mut().text_edit_bg_color = Some(colors().pane);
            match dialog {
                Dialog::Settings => settings_form(ui, settings, commands),
                Dialog::About => about(ui, commands),
                Dialog::Rename { id, title } => rename(ui, *id, title, commands),
                Dialog::Unsaved(next) => unsaved(ui, next, &at_risk, commands),
            }
        });
    if modal.should_close() && commands.is_empty() {
        commands.push(Command::CloseDialog);
    }
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(theme::semibold(theme::TITLE)));
    ui.add_space(10.0);
}

/// The buttons at the end of a dialog, from the right: the primary one first.
fn buttons(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.add_space(18.0);
    let size = vec2(ui.available_width(), theme::CONTROL_HEIGHT);
    let layout = Layout::right_to_left(Align::Center);
    ui.allocate_ui_with_layout(size, layout, content);
}

fn cancel(ui: &mut Ui, commands: &mut Vec<Command>) {
    if ui.button("Cancel").clicked() {
        commands.push(Command::CloseDialog);
    }
}

fn rename(ui: &mut Ui, id: u64, title: &mut String, commands: &mut Vec<Command>) {
    heading(ui, "Rename");
    let field = widgets::field(ui, "New name", title, "");
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if !field.has_focus() && !entered && ui.memory(|memory| memory.focused().is_none()) {
        field.request_focus();
    }
    let new = title.trim();
    buttons(ui, |ui| {
        let clicked = widgets::primary(ui, !new.is_empty(), "Rename").clicked();
        if (clicked || entered) && !new.is_empty() {
            commands.push(Command::Rename(id, new.to_owned()));
        }
        cancel(ui, commands);
    });
}

fn unsaved(ui: &mut Ui, next: &Next, names: &[String], commands: &mut Vec<Command>) {
    heading(ui, "Save your changes?");
    let what = match next {
        Next::New => "starting a new one",
        Next::Open(_) => "opening another one",
        Next::Close(_) => "closing it",
        Next::Quit => "quitting",
    };
    let text = match names {
        [name] => format!("{name} has changes that are lost by {what} without saving."),
        _ => {
            let names = names.join(", ");
            format!("These files have changes that are lost by {what} without saving: {names}.")
        }
    };
    let save = if names.len() > 1 { "Save all" } else { "Save" };
    ui.label(RichText::new(text).color(colors().muted));
    buttons(ui, |ui| {
        if widgets::primary(ui, true, save).clicked() {
            commands.push(Command::SaveAnd(next.clone()));
        }
        cancel(ui, commands);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            if widgets::danger(ui, true, "Don’t save").clicked() {
                commands.push(Command::Discard(next.clone()));
            }
        });
    });
}

fn about(ui: &mut Ui, commands: &mut Vec<Command>) {
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(40.0, 30.0), Sense::hover());
        let (pane, lamp, dot) = (colors().muted, colors().lamp_line, colors().raise);
        icons::logo(ui.painter(), rect.center(), pane, lamp, dot);
        heading(ui, APP_NAME);
        let version = concat!("Version ", env!("CARGO_PKG_VERSION"));
        ui.label(version);
        ui.add_space(6.0);
        let text = RichText::new(env!("CARGO_PKG_DESCRIPTION"));
        ui.label(text.color(colors().muted));
        ui.add_space(6.0);
        let text = "Run it with the word \u{201c}licenses\u{201d} in a terminal to read them.";
        ui.label(RichText::new(text).small().color(colors().muted));
    });
    buttons(ui, |ui| {
        if ui.button("Close").clicked() {
            commands.push(Command::CloseDialog);
        }
    });
}

/// Changes take effect and are saved at once, so there is nothing to confirm.
fn settings_form(ui: &mut Ui, settings: Settings, commands: &mut Vec<Command>) {
    heading(ui, "Settings");
    let height = (ui.ctx().content_rect().height() - 200.0).max(160.0);
    ScrollArea::vertical().max_height(height).show(ui, |ui| {
        let mut appearance = settings.appearance;
        widgets::setting(ui, "Theme", "Light or dark, or like the system", |ui| {
            let themes = [
                (ThemeChoice::System, "System"),
                (ThemeChoice::Light, "Light"),
                (ThemeChoice::Dark, "Dark"),
                (ThemeChoice::HighContrast, "High contrast"),
            ];
            widgets::choice(ui, "Theme", &mut appearance.theme, &themes);
        });
        widgets::setting(ui, "Row height", "Roomy rows are easier to hit", |ui| {
            let heights = [(false, "Compact"), (true, "Roomy")];
            widgets::segmented(ui, &mut appearance.roomy, &heights);
        });
        let help = "Nothing fades or slides";
        widgets::setting(ui, "Reduce motion", help, |ui| {
            let choices = [(false, "Off"), (true, "On")];
            widgets::segmented(ui, &mut appearance.reduce_motion, &choices);
        });
        let help = "Of the text in the editor";
        widgets::setting(ui, "Text size", help, |ui| {
            let sizes = [
                (TextSize::Small, "Small"),
                (TextSize::Medium, "Medium"),
                (TextSize::Large, "Large"),
            ];
            widgets::segmented(ui, &mut appearance.text_size, &sizes);
        });
        if appearance != settings.appearance {
            commands.push(Command::SetAppearance(appearance));
        }
        let mut reopen = settings.reopen;
        let help = "Continue with what was open last";
        widgets::setting(ui, "Reopen the last files", help, |ui| {
            let choices = [(false, "Off"), (true, "On")];
            widgets::segmented(ui, &mut reopen, &choices);
        });
        if reopen != settings.reopen {
            commands.push(Command::SetReopen(reopen));
        }
    });
    buttons(ui, |ui| {
        if widgets::primary(ui, true, "Done").clicked() {
            commands.push(Command::CloseDialog);
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let text = RichText::new("Changes save as you make them");
            ui.label(text.small().color(colors().muted));
        });
    });
}
