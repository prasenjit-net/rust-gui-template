//! Rows, a tree and a table.
use super::{group, note};
use crate::ui::{
    icons::{self, Icon},
    theme::{self, colors},
    widgets,
};
use eframe::egui::{
    Align2, Frame, Id, Rect, Role, Sense, Stroke, TextEdit, Ui, WidgetInfo, pos2, vec2,
};
use std::collections::BTreeSet;

struct Entry {
    on: bool,
    key: String,
    value: String,
}

impl Entry {
    fn new(on: bool, key: &str, value: &str) -> Self {
        Self {
            on,
            key: key.into(),
            value: value.into(),
        }
    }
}

pub(super) struct State {
    selected: usize,
    folded: BTreeSet<&'static str>,
    entries: Vec<Entry>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: 1,
            folded: BTreeSet::from(["assets"]),
            entries: vec![
                Entry::new(true, "status", "in_transit"),
                Entry::new(true, "limit", "4"),
                Entry::new(false, "carrier", "norrland"),
            ],
        }
    }
}

const FILES: [(&str, &[&str]); 3] = [
    ("src", &["main.rs", "app.rs", "ui.rs"]),
    ("assets", &["app.png"]),
    ("docs", &["DESIGN.md"]),
];

pub(super) fn show(ui: &mut Ui, state: &mut State) {
    group(ui, "Tree", |ui| {
        framed(ui, |ui| {
            let mut index = 0;
            for (folder, files) in FILES {
                let open = !state.folded.contains(folder);
                let (rect, response) =
                    widgets::list_row(ui, folder, false, Role::TreeItem, Sense::click());
                let at = pos2(rect.left() + 14.0, rect.center().y);
                widgets::caret(ui, at, response.id.with("open"), open, colors().muted);
                name(ui, rect, 26.0, Icon::Folder, folder);
                let count = pos2(rect.right() - 18.0, rect.center().y);
                widgets::count_badge(ui, count, files.len());
                if response.clicked() && !state.folded.remove(folder) {
                    state.folded.insert(folder);
                }
                for file in files.iter() {
                    index += 1;
                    if open {
                        let on = state.selected == index;
                        let (rect, response) =
                            widgets::list_row(ui, file, on, Role::TreeItem, Sense::click());
                        widgets::row_menu(ui, rect, &response, file, |ui| {
                            widgets::menu_item(ui, true, Some(Icon::Copy), "Copy path", "");
                            widgets::menu_item(ui, false, Some(Icon::Trash), "Delete", "");
                        });
                        name(ui, rect, 42.0, Icon::Rows, file);
                        if response.clicked() {
                            state.selected = index;
                        }
                    }
                }
            }
        });
        note(
            ui,
            "Yellow marks where you are. The menu of a row is behind the dots and a right click.",
        );
    });

    group(ui, "Table", |ui| {
        table(ui, &mut state.entries);
        note(
            ui,
            "Typing into the last row adds one. The tick turns a row off without losing it.",
        );
    });
}

fn name(ui: &Ui, rect: Rect, indent: f32, icon: Icon, text: &str) {
    let at = pos2(rect.left() + indent + 6.0, rect.center().y);
    icons::paint(ui.painter(), at, 15.0, icon, colors().muted);
    let at = pos2(rect.left() + indent + 22.0, rect.center().y);
    let font = theme::sans(theme::BODY);
    let width = rect.right() - at.x - 40.0;
    let align = Align2::LEFT_CENTER;
    widgets::line(ui, at, align, text, font, colors().text, width);
}

fn framed(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    Frame::new()
        .stroke(Stroke::new(1.0, colors().border))
        .corner_radius(theme::CONTROL_RADIUS)
        .inner_margin(4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        });
}

/// Names and values, each with a switch.
fn table(ui: &mut Ui, entries: &mut Vec<Entry>) {
    const ROW: f32 = 32.0;
    const TICK: f32 = 36.0;
    let border = Stroke::new(1.0, colors().border);
    let size = vec2(ui.available_width(), ROW * (entries.len() + 2) as f32);
    let (rect, whole) = ui.allocate_exact_size(size, Sense::hover());
    let middle = rect.left() + TICK + (rect.width() - 2.0 * TICK) * 0.42;
    let painter = ui.painter().clone();
    let columns = [rect.left() + TICK, middle, rect.right() - TICK];
    for (index, name) in ["Name", "Value"].into_iter().enumerate() {
        let at = pos2(columns[index] + 10.0, rect.top() + ROW / 2.0);
        let font = theme::semibold(12.0);
        painter.text(at, Align2::LEFT_CENTER, name, font, colors().muted);
    }
    let mut remove = None;
    // One more than there are: the row that adds one.
    let mut new = Entry::new(true, "", "");
    let count = entries.len();
    for index in 0..=count {
        let is_new = index == count;
        let entry = entries.get_mut(index).unwrap_or(&mut new);
        let top = rect.top() + ROW * (index + 1) as f32;
        let row = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), ROW));
        painter.hline(row.x_range(), top, border);
        let id = whole.id.with(index);
        if !is_new {
            let place = Rect::from_center_size(
                pos2(row.left() + TICK / 2.0, row.center().y),
                vec2(24.0, 24.0),
            );
            let tick = ui.interact(place, id.with("on"), Sense::click());
            if tick.clicked() {
                entry.on = !entry.on;
            }
            tick.widget_info(|| {
                WidgetInfo::selected(Role::CheckBox, true, entry.on, format!("Use {}", entry.key))
            });
            widgets::tick(ui, place.center(), entry.on, &tick);
        }
        let ink = if entry.on {
            colors().text
        } else {
            colors().muted
        };
        for (column, text, hint) in [(0, &mut entry.key, "Name"), (1, &mut entry.value, "Value")] {
            let place = Rect::from_x_y_ranges(columns[column]..=columns[column + 1], row.y_range());
            cell(ui, id.with(hint), place, text, hint, ink);
        }
        if !is_new {
            let place = Rect::from_center_size(
                pos2(row.right() - TICK / 2.0, row.center().y),
                vec2(24.0, 24.0),
            );
            let builder = eframe::egui::UiBuilder::new().id_salt(id).max_rect(place);
            ui.scope_builder(builder, |ui| {
                if widgets::small_icon(ui, Icon::Cross, "Remove row").clicked() {
                    remove = Some(index);
                }
            });
        }
    }
    for x in columns {
        painter.vline(x, rect.y_range(), border);
    }
    let radius = theme::CONTROL_RADIUS;
    painter.rect_stroke(rect, radius, border, eframe::egui::StrokeKind::Inside);
    if !new.key.is_empty() || !new.value.is_empty() {
        entries.push(new);
    }
    if let Some(index) = remove {
        entries.remove(index);
    }
}

/// A field without a frame of its own; the lines of the table are enough.
fn cell(
    ui: &mut Ui,
    id: Id,
    place: Rect,
    text: &mut String,
    hint: &str,
    ink: eframe::egui::Color32,
) {
    let edit = TextEdit::singleline(text)
        .id(id)
        .font(theme::mono(12.5))
        .text_color(ink)
        .hint_text(eframe::egui::RichText::new(hint).color(colors().muted))
        .frame(Frame::new().inner_margin(vec2(10.0, 0.0)))
        .align(Align2::LEFT_CENTER);
    let response = widgets::named(ui.put(place, edit), hint);
    if response.has_focus() {
        let ring = Stroke::new(1.0, colors().lamp_line);
        let kind = eframe::egui::StrokeKind::Inside;
        ui.painter().rect_stroke(place.shrink(1.0), 3.0, ring, kind);
    }
}
