//! The sidebar: a row of views at the top, and the current one below it.
use super::{
    icons::{self, Icon},
    theme::{self, colors},
    widgets,
};
use crate::app::{App, Command, Page, SidebarView};
use eframe::egui::{Align2, Rect, Role, ScrollArea, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

pub(crate) fn show(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    switcher(ui, app, commands);
    match app.sidebar {
        SidebarView::Items => items(ui, app, commands),
        SidebarView::Components => components(ui, app, commands),
    }
}

/// The current view is spelled out; the others are icons.
fn switcher(ui: &mut Ui, app: &App, commands: &mut Vec<Command>) {
    const HEIGHT: f32 = 32.0;
    const INSET: f32 = 7.0;
    const ICON: f32 = 40.0;
    let open = app.document.content.progress().open();
    let views = [
        (SidebarView::Items, Icon::Check, "Items", open),
        (SidebarView::Components, Icon::Columns, "Components", 0),
    ];
    let size = vec2(ui.available_width(), HEIGHT + INSET);
    let (strip, _) = ui.allocate_exact_size(size, Sense::hover());
    let others = (ICON + 2.0) * (views.len() - 1) as f32;
    let mut left = strip.left() + INSET;
    for (view, icon, name, count) in views {
        let on = app.sidebar == view;
        let width = if on {
            strip.width() - 2.0 * INSET - others
        } else {
            ICON
        };
        let place = Rect::from_min_size(pos2(left, strip.top() + INSET), vec2(width, HEIGHT));
        left = place.right() + 2.0;
        let response = ui.interact(place, ui.scope_id().with(name), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, name));
        if on || response.hovered() || response.has_focus() {
            let fill = colors().raise;
            ui.painter().rect_filled(place, theme::CONTROL_RADIUS, fill);
        }
        let ink = if on { colors().text } else { colors().muted };
        let center = place.center();
        if on {
            let font = theme::medium(theme::BODY);
            let text = widgets::text_width(ui, name, font.clone());
            let badge = if count > 0 { 26.0 } else { 0.0 };
            let start = center.x - (16.0 + 7.0 + text + badge) / 2.0;
            let at = pos2(start + 8.0, center.y);
            icons::paint(ui.painter(), at, 16.0, icon, ink);
            let at = pos2(start + 23.0, center.y);
            let align = Align2::LEFT_CENTER;
            let shown = widgets::line(ui, at, align, name, font, ink, width - 50.0);
            widgets::count_badge(ui, pos2(shown.right() + 16.0, center.y), count);
            widgets::underline(ui, pos2(center.x, place.bottom() - 1.0), 22.0);
        } else {
            icons::paint(ui.painter(), center, 16.0, icon, ink);
        }
        if response.on_hover_text(name).clicked() && !on {
            commands.push(Command::ShowSidebar(view));
        }
    }
}

/// Rows start and end a little inside of the pane.
fn rows(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| inset(ui, add));
}

fn inset(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let margin = eframe::egui::Margin::symmetric(6, 0);
    eframe::egui::Frame::new()
        .inner_margin(margin)
        .show(ui, add);
}

fn items(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    widgets::panel_header(ui, &app.document.content.title, |ui| {
        if widgets::small_icon(ui, Icon::Plus, "Add an item").clicked() {
            commands.push(Command::AddItem("New item".into()));
            commands.push(Command::Show(Page::Checklist));
        }
    });
    inset(ui, |ui| {
        widgets::search_field(ui, "Filter items", &mut app.filter);
    });
    ui.add_space(6.0);
    let wanted = app.filter.trim().to_lowercase();
    let found = app.document.content.items.iter();
    let found: Vec<_> = found
        .filter(|item| item.title.to_lowercase().contains(&wanted))
        .collect();
    if found.is_empty() {
        let (title, text) = if wanted.is_empty() {
            ("No items yet", "Add the first one with the plus above.")
        } else {
            ("Nothing matches", "Try fewer letters.")
        };
        widgets::empty(ui, title, text, |_| ());
        return;
    }
    rows(ui, |ui| {
        for item in found {
            let on = app.selected == Some(item.id);
            let (rect, response) =
                widgets::list_row(ui, &item.title, on, Role::ListItem, Sense::click());
            let right = widgets::row_menu(ui, rect, &response, &item.title, |ui| {
                super::checklist::item_menu(ui, item.id, commands);
            });
            let center = rect.center().y;
            let at = pos2(rect.left() + 18.0, center);
            if item.done {
                let tint = colors().success;
                icons::paint(ui.painter(), at, 14.0, Icon::Check, tint);
            } else {
                let ring = Stroke::new(1.3, colors().muted);
                ui.painter().circle_stroke(at, 4.0, ring);
            }
            let at = pos2(rect.left() + 32.0, center);
            let ink = if item.done {
                colors().muted
            } else {
                colors().text
            };
            let font = theme::sans(theme::BODY);
            let align = Align2::LEFT_CENTER;
            widgets::line(ui, at, align, &item.title, font, ink, right - at.x);
            if response.clicked() {
                commands.push(Command::Select(item.id));
            }
        }
    });
}

fn components(ui: &mut Ui, app: &App, commands: &mut Vec<Command>) {
    widgets::panel_header(ui, "Component gallery", |_| ());
    rows(ui, |ui| {
        for page in Page::GALLERY {
            let on = app.page() == Some(page);
            let (rect, response) =
                widgets::list_row(ui, page.name(), on, Role::ListItem, Sense::click());
            let center = rect.center().y;
            let ink = if on { colors().text } else { colors().muted };
            let at = pos2(rect.left() + 18.0, center);
            icons::paint(ui.painter(), at, 15.0, page.icon(), ink);
            let at = pos2(rect.left() + 34.0, center);
            let font = theme::sans(theme::BODY);
            let align = Align2::LEFT_CENTER;
            let width = rect.right() - at.x - 6.0;
            widgets::line(ui, at, align, page.name(), font, colors().text, width);
            if response.clicked() {
                commands.push(Command::Show(page));
            }
        }
    });
}
