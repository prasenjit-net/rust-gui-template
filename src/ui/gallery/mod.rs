//! The component gallery: every shared component in every state, to look up how
//! it is used and to see a change to it in all themes. A real app may keep it
//! behind a debug switch, or delete this folder and [`Page::GALLERY`].
mod charts;
mod colors;
mod controls;
mod editor;
mod feedback;
mod lists;

use super::theme::{self, colors as palette};
use crate::app::{App, Command, Page};
use eframe::egui::{Frame, Margin, RichText, ScrollArea, Ui};

/// What was typed and chosen in the gallery. It is not saved.
#[derive(Default)]
pub(crate) struct Gallery {
    controls: controls::State,
    lists: lists::State,
    editor: editor::State,
}

pub(crate) fn show(ui: &mut Ui, page: Page, app: &mut App, commands: &mut Vec<Command>) {
    let intro = match page {
        Page::Controls => "Buttons, choices and fields, all from ui/widgets.rs.",
        Page::Lists => "Rows with menus, a tree, and a table that can be edited.",
        Page::Editor => "Text and code, from crates/editor. Text files open in it.",
        Page::Feedback => "What the app says, and where: status line, toast, dialog.",
        Page::Charts => "Lines and bars in the colors of the theme.",
        Page::Colors => "The roles of colors, text sizes and icons.",
        Page::Checklist | Page::File(_) => "",
    };
    ScrollArea::vertical()
        .id_salt(page)
        .auto_shrink(false)
        .show(ui, |ui| {
            Frame::new().inner_margin(Margin::same(20)).show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(820.0));
                ui.heading(page.name());
                ui.add_space(3.0);
                ui.label(RichText::new(intro).color(palette().muted));
                match page {
                    Page::Controls => controls::show(ui, &mut app.gallery.controls),
                    Page::Lists => lists::show(ui, &mut app.gallery.lists),
                    Page::Editor => editor::show(ui, &mut app.gallery.editor),
                    Page::Feedback => feedback::show(ui, app, commands),
                    Page::Charts => charts::show(ui),
                    Page::Colors => colors::show(ui),
                    Page::Checklist | Page::File(_) => {}
                }
                ui.add_space(12.0);
            });
        });
}

/// Examples that belong together.
fn group<R>(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(24.0);
    ui.label(RichText::new(title).font(theme::semibold(theme::TITLE)));
    ui.add_space(10.0);
    ui.push_id(title, content).inner
}

/// Examples next to each other, on several lines if need be.
fn samples(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = eframe::egui::vec2(10.0, 8.0);
        content(ui);
    });
}

/// An example with its name above it.
fn labeled(ui: &mut Ui, name: &str, content: impl FnOnce(&mut Ui)) {
    ui.label(RichText::new(name).small().color(palette().muted));
    ui.add_space(5.0);
    content(ui);
    ui.add_space(14.0);
}

/// Two columns if there is room for them, else one below the other.
fn columns(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    if ui.available_width() < 520.0 {
        left(ui);
        right(ui);
        return;
    }
    ui.spacing_mut().item_spacing.x = 28.0;
    ui.columns(2, |columns| {
        for column in columns.iter_mut() {
            column.spacing_mut().item_spacing.x = 8.0;
        }
        left(&mut columns[0]);
        right(&mut columns[1]);
    });
}

fn note(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).small().color(palette().muted));
}

/// How a control reads in the code.
fn code(ui: &mut Ui, text: &str) {
    let text = RichText::new(text).font(theme::mono(11.5));
    ui.label(text.color(palette().muted));
}
