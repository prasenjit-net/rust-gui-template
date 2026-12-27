//! The page of the example document.
use super::{
    icons::Icon,
    theme::{self, colors},
    widgets,
};
use crate::app::{App, Command};
use eframe::egui::{
    Align2, Color32, Id, Key, Label, Margin, Rect, RichText, Role, ScrollArea, Sense, Ui,
    WidgetInfo, pos2, vec2,
};
use starter_core::{Item, Priority};

/// Which items are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shown {
    #[default]
    All,
    Open,
    Done,
}

pub(crate) fn priority_color(priority: Priority) -> Color32 {
    match priority {
        Priority::High => colors().warning,
        Priority::Normal => colors().info,
        Priority::Low => colors().muted,
    }
}

/// What can be done with an item, wherever it is listed.
pub(crate) fn item_menu(ui: &mut Ui, id: u64, commands: &mut Vec<Command>) {
    if widgets::menu_item(ui, true, Some(Icon::Pen), "Rename…", "").clicked() {
        commands.push(Command::AskRename(id));
    }
    widgets::separator(ui);
    if widgets::menu_item(ui, true, Some(Icon::Trash), "Delete", "").clicked() {
        commands.push(Command::Delete(id));
    }
}

pub(crate) fn show(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    let progress = app.document.content.progress();
    let shown_id = Id::unique("checklist-shown");
    let mut shown = ui
        .data(|data| data.get_temp::<Shown>(shown_id))
        .unwrap_or_default();
    let frame = eframe::egui::Frame::new().inner_margin(Margin {
        left: 20,
        right: 20,
        top: 16,
        bottom: 0,
    });
    frame.show(ui, |ui| {
        widgets::row(ui, 30.0, |ui| {
            widgets::rest(ui, |ui| {
                if widgets::primary(ui, app.document.dirty(), "Save").clicked() {
                    commands.push(Command::Save);
                }
                let title = RichText::new(&app.document.content.title).heading();
                let width = ui.available_width();
                ui.allocate_ui_with_layout(
                    vec2(width, 30.0),
                    eframe::egui::Layout::left_to_right(eframe::egui::Align::Center),
                    |ui| ui.add(Label::new(title).truncate()),
                );
            });
        });
        ui.add_space(8.0);
        widgets::row(ui, 20.0, |ui| {
            widgets::progress(ui, "Done", progress.share(), 160.0);
            let text = format!("{} of {} done", progress.done, progress.total);
            ui.label(RichText::new(text).color(colors().muted));
        });
        ui.add_space(10.0);
        if let Some(title) = add_field(ui) {
            commands.push(Command::AddItem(title));
        }
        ui.add_space(6.0);
        widgets::row(ui, 34.0, |ui| {
            let sections = [
                (Shown::All, "All", progress.total.to_string()),
                (Shown::Open, "Open", progress.open().to_string()),
                (Shown::Done, "Done", progress.done.to_string()),
            ];
            widgets::sections(ui, &mut shown, &sections);
        });
    });
    ui.data_mut(|data| data.insert_temp(shown_id, shown));
    ui.add_space(6.0);

    let fits = |item: &Item| match shown {
        Shown::All => true,
        Shown::Open => !item.done,
        Shown::Done => item.done,
    };
    if !app.document.content.items.iter().any(fits) {
        let (title, text) = match shown {
            Shown::All => (
                "Nothing here yet",
                "Type above and press Enter to add an item.",
            ),
            Shown::Open => ("All done", "Nothing is open any more."),
            Shown::Done => ("Nothing is done yet", "Tick an item to see it here."),
        };
        widgets::empty(ui, title, text, |_| ());
        return;
    }
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let margin = Margin::symmetric(14, 0);
        eframe::egui::Frame::new()
            .inner_margin(margin)
            .show(ui, |ui| {
                for item in &mut app.document.content.items {
                    if fits(item) {
                        let selected = app.selected == Some(item.id);
                        row(ui, item, selected, commands);
                    }
                }
                ui.add_space(14.0);
            });
    });
}

/// Returns the title of a new item when Enter is pressed.
fn add_field(ui: &mut Ui) -> Option<String> {
    let id = Id::unique("new-item");
    let mut text = ui
        .data(|data| data.get_temp::<String>(id))
        .unwrap_or_default();
    let field = widgets::field(ui, "Add an item", &mut text, "Add an item and press Enter");
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    let title = (entered && !text.trim().is_empty()).then(|| std::mem::take(&mut text));
    if entered {
        // Ready for the next one.
        field.request_focus();
    }
    ui.data_mut(|data| data.insert_temp(id, text));
    title
}

fn row(ui: &mut Ui, item: &mut Item, selected: bool, commands: &mut Vec<Command>) {
    let (rect, response) =
        widgets::list_row(ui, &item.title, selected, Role::ListItem, Sense::click());
    let center = rect.center().y;
    let place = Rect::from_center_size(pos2(rect.left() + 20.0, center), vec2(24.0, 24.0));
    let tick = ui.interact(place, response.id.with("done"), Sense::click());
    if tick.clicked() {
        item.done = !item.done;
    }
    tick.widget_info(|| {
        let name = format!("Done: {}", item.title);
        WidgetInfo::selected(Role::CheckBox, true, item.done, name)
    });
    widgets::tick(ui, place.center(), item.done, &tick);

    let mut right = widgets::row_menu(ui, rect, &response, &item.title, |ui| {
        item_menu(ui, item.id, commands);
    });
    if item.priority != Priority::Normal {
        let name = item.priority.name();
        let font = theme::medium(theme::SMALL);
        let color = priority_color(item.priority);
        let at = pos2(right - 8.0, center);
        let align = Align2::RIGHT_CENTER;
        right = widgets::line(ui, at, align, name, font, color, 80.0).left();
    }
    let ink = if item.done {
        colors().muted
    } else {
        colors().text
    };
    let at = pos2(rect.left() + 40.0, center);
    let font = theme::sans(theme::BODY);
    let width = right - at.x - 8.0;
    let title = widgets::line(ui, at, Align2::LEFT_CENTER, &item.title, font, ink, width);
    if item.done {
        let stroke = eframe::egui::Stroke::new(1.0, ink);
        ui.painter()
            .hline(title.x_range(), title.center().y + 0.5, stroke);
    }
    if response.double_clicked() {
        commands.push(Command::AskRename(item.id));
    } else if response.clicked() {
        commands.push(Command::Select(item.id));
    }
}
