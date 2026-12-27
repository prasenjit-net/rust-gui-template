//! The strip of open tabs. They can be dragged to another place.
use super::{
    icons::{self, Icon},
    theme::{self, colors},
    widgets,
};
use crate::app::{App, Command, Page};
use eframe::egui::{
    Align2, Rect, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2, scroll_area::ScrollBarVisibility,
    vec2,
};

const HEIGHT: f32 = 40.0;

/// The index of the tab being dragged.
struct Dragged(usize);

pub(crate) fn show(ui: &mut Ui, app: &App, commands: &mut Vec<Command>) {
    let size = vec2(ui.available_width(), HEIGHT);
    let (strip, _) = ui.allocate_exact_size(size, Sense::hover());
    let edge = eframe::egui::Stroke::new(1.0, colors().border);
    ui.painter()
        .hline(strip.x_range(), strip.bottom() - 0.5, edge);
    widgets::area(ui, "tabs", strip, |ui| {
        ScrollArea::horizontal()
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
            .auto_shrink(false)
            .show(ui, |ui| {
                widgets::row(ui, HEIGHT, |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(5.0);
                    for (index, page) in app.tabs.iter().enumerate() {
                        tab(ui, app, index, *page, commands);
                    }
                });
            });
    });
}

fn tab(ui: &mut Ui, app: &App, index: usize, page: Page, commands: &mut Vec<Command>) {
    let active = index == app.active;
    let document = page == Page::Checklist;
    let name = if document {
        app.document.name()
    } else {
        page.name().into()
    };
    let font = theme::medium(theme::BODY);
    let text = widgets::text_width(ui, &name, font.clone()).min(170.0);
    let size = vec2(11.0 + 16.0 + 7.0 + text + 6.0 + 22.0 + 5.0, HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, format!("{name} tab")));
    // Come into view when it becomes the active one, however that happened.
    let seen = ui.scope_id().with("active");
    if active && ui.data(|data| data.get_temp(seen)) != Some(page) {
        ui.data_mut(|data| data.insert_temp(seen, page));
        response.scroll_to_me(None);
    }
    let hovered = response.contains_pointer();
    let center = rect.center().y;
    if (hovered && !active) || response.has_focus() {
        let place = rect.shrink2(vec2(2.0, 6.0));
        let fill = colors().control_hover;
        ui.painter().rect_filled(place, theme::ROW_RADIUS, fill);
    }
    let ink = if active || hovered {
        colors().text
    } else {
        colors().muted
    };
    let at = pos2(rect.left() + 19.0, center);
    icons::paint(ui.painter(), at, 15.0, page.icon(), ink);
    let at = pos2(rect.left() + 34.0, center);
    let align = Align2::LEFT_CENTER;
    let shown = widgets::line(ui, at, align, &name, font, ink, text + 1.0);
    if active {
        widgets::underline(ui, pos2(shown.center().x, rect.bottom() - 2.0), 22.0);
    }

    let button = Rect::from_center_size(pos2(rect.right() - 16.0, center), vec2(20.0, 20.0));
    let close = ui.interact(button, response.id.with("close"), Sense::click());
    close.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Close {name}")));
    if close.hovered() || close.has_focus() {
        let fill = colors().control_hover;
        ui.painter().rect_filled(button, 5.0, fill);
    }
    if document && app.document.dirty() && !close.hovered() {
        widgets::lamp_dot(ui, button.center());
    } else if active || hovered || close.has_focus() {
        icons::paint(ui.painter(), button.center(), 12.0, Icon::Cross, ink);
    }

    response.dnd_set_drag_payload(Dragged(index));
    if response
        .dnd_hover_payload::<Dragged>()
        .is_some_and(|dragged| dragged.0 != index)
    {
        let edge = Rect::from_x_y_ranges(rect.left()..=rect.left() + 2.0, rect.y_range());
        ui.painter().rect_filled(edge, 1.0, colors().lamp_line);
    }
    if let Some(dragged) = response.dnd_release_payload::<Dragged>()
        && dragged.0 != index
    {
        let from = dragged.0;
        commands.push(Command::MoveTab { from, to: index });
    }
    if close.clicked() || response.middle_clicked() {
        commands.push(Command::CloseTab(index));
    } else if response.clicked() {
        commands.push(Command::Activate(index));
    }
}
