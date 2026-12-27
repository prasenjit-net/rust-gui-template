//! Buttons, choices and fields.
use super::{columns, group, labeled, note, samples};
use crate::ui::{icons::Icon, widgets};
use eframe::egui::{DragValue, Slider, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    List,
    Board,
    Table,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    General,
    Members,
    History,
}

pub(super) struct State {
    bold: bool,
    notify: bool,
    done: bool,
    view: View,
    section: Section,
    fruit: usize,
    name: String,
    search: String,
    password: String,
    note: String,
    volume: f32,
    copies: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bold: true,
            notify: true,
            done: true,
            view: View::List,
            section: Section::General,
            fruit: 1,
            name: "Paper boat".into(),
            search: String::new(),
            password: "secret".into(),
            note: String::new(),
            volume: 40.0,
            copies: 2,
        }
    }
}

pub(super) fn show(ui: &mut Ui, state: &mut State) {
    group(ui, "Buttons", |ui| {
        samples(ui, |ui| {
            widgets::primary(ui, true, "Primary");
            let _ = ui.button("Ordinary");
            widgets::danger(ui, true, "Delete forever");
            widgets::primary(ui, false, "Not now");
            ui.add_enabled_ui(false, |ui| ui.button("Not now either"));
        });
        note(
            ui,
            "One primary button for each view: the thing to do here. Danger is for what cannot be undone.",
        );
        ui.add_space(12.0);
        samples(ui, |ui| {
            widgets::icon_button(ui, Icon::Copy, "Copy");
            widgets::icon_button(ui, Icon::Pen, "Edit");
            widgets::small_icon(ui, Icon::Trash, "Delete, for use in rows");
            if widgets::toggle_button(ui, Icon::Sun, "A switch as an icon", state.bold).clicked() {
                state.bold = !state.bold;
            }
            ui.add_enabled_ui(false, |ui| widgets::icon_button(ui, Icon::Save, "Disabled"));
        });
        note(
            ui,
            "Every icon has a tooltip, which is also what screen readers say.",
        );
    });

    group(ui, "Choices", |ui| {
        columns(
            ui,
            |ui| {
                labeled(ui, "Switch: takes effect at once", |ui| {
                    widgets::switch(ui, &mut state.notify, "Send notifications");
                    ui.add_enabled_ui(false, |ui| {
                        widgets::switch(ui, &mut false, "Needs an account");
                    });
                });
                labeled(ui, "Checkbox: something to include", |ui| {
                    widgets::checkbox(ui, &mut state.done, "Include finished items");
                });
            },
            |ui| {
                labeled(ui, "Segments: a few short values", |ui| {
                    let views = [
                        (View::List, "List"),
                        (View::Board, "Board"),
                        (View::Table, "Table"),
                    ];
                    widgets::segmented(ui, &mut state.view, &views);
                });
                labeled(ui, "List: many values", |ui| {
                    let fruits = ["Apple", "Banana", "Cherry", "Damson", "Elderberry"];
                    let fruits: Vec<_> = fruits.into_iter().enumerate().collect();
                    widgets::choice(ui, "Fruit", &mut state.fruit, &fruits);
                });
            },
        );
        labeled(ui, "Sections: parts of one thing", |ui| {
            widgets::row(ui, 34.0, |ui| {
                let sections = [
                    (Section::General, "General", String::new()),
                    (Section::Members, "Members", "12".into()),
                    (Section::History, "History", String::new()),
                ];
                widgets::sections(ui, &mut state.section, &sections);
            });
        });
    });

    group(ui, "Fields", |ui| {
        columns(
            ui,
            |ui| {
                labeled(ui, "Text", |ui| {
                    widgets::field(ui, "Name", &mut state.name, "Name");
                });
                labeled(ui, "Search", |ui| {
                    widgets::search_field(ui, "Search", &mut state.search);
                });
                labeled(ui, "Password", |ui| {
                    widgets::password_field(ui, "Password", &mut state.password);
                });
            },
            |ui| {
                labeled(ui, "Longer text", |ui| {
                    widgets::text_area(ui, "Note", &mut state.note, "Anything worth knowing");
                });
                labeled(ui, "Numbers", |ui| {
                    ui.horizontal(|ui| {
                        let slider = Slider::new(&mut state.volume, 0.0..=100.0)
                            .show_value(false)
                            .trailing_fill(true);
                        widgets::named(ui.add(slider), "Volume");
                        let copies = DragValue::new(&mut state.copies).range(1..=99);
                        widgets::named(ui.add(copies.suffix(" copies")), "Copies");
                    });
                });
            },
        );
    });
}
