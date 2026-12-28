//! The title bar: menus, the way into the command palette, and switches for
//! the panes.
use super::{
    icons::{self, Icon},
    notices,
    theme::{self, colors},
    widgets::{self, shortcut},
};
use crate::{
    APP_NAME,
    app::{App, Command, Page, SidebarView},
};
use eframe::egui::{
    self, Align2, Button, MenuBar, Rect, Role, Sense, Stroke, StrokeKind, Ui, ViewportCommand,
    WidgetInfo, pos2, vec2,
};

/// Something that can be chosen from a menu or the command palette.
pub(crate) struct Entry {
    pub(crate) name: &'static str,
    pub(crate) icon: Icon,
    pub(crate) shortcut: String,
    pub(crate) enabled: bool,
    pub(crate) command: Command,
}

fn entry(name: &'static str, icon: Icon, command: Command) -> Entry {
    Entry {
        name,
        icon,
        shortcut: String::new(),
        enabled: true,
        command,
    }
}

impl Entry {
    fn key(self, key: &str) -> Self {
        Self {
            shortcut: shortcut(key),
            ..self
        }
    }

    fn when(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
}

/// The menus, with their entries in groups. The command palette lists the same.
pub(crate) fn menus(app: &App) -> Vec<(&'static str, Vec<Vec<Entry>>)> {
    // Disabled without a selected item, so its id does not matter then.
    let item = app.selected.unwrap_or_default();
    let text = app.active_file();
    let any_item = app.selected.is_some() && text.is_none();
    vec![
        (
            "File",
            vec![
                vec![
                    entry("New checklist", Icon::Plus, Command::New).key("N"),
                    entry("New text file", Icon::File, Command::NewText).key("Shift+N"),
                    entry("Open…", Icon::Folder, Command::Open).key("O"),
                ],
                vec![
                    entry("Save", Icon::Save, Command::Save).key("S"),
                    entry("Save as…", Icon::Save, Command::SaveAs).key("Shift+S"),
                ],
                vec![
                    entry("Close tab", Icon::Cross, Command::CloseTab(app.active))
                        .key("W")
                        .when(app.page().is_some()),
                    entry("Settings…", Icon::Gear, Command::AskSettings).key(","),
                    entry("Quit", Icon::Cross, Command::Quit).key("Q"),
                ],
            ],
        ),
        (
            "Edit",
            vec![
                vec![
                    entry("Undo", Icon::Undo, Command::Undo)
                        .key("Z")
                        .when(text.is_some_and(|file| file.buffer.can_undo())),
                    entry("Redo", Icon::Redo, Command::Redo)
                        .key("Shift+Z")
                        .when(text.is_some_and(|file| file.buffer.can_redo())),
                ],
                vec![
                    entry("Find…", Icon::Search, Command::Find { replace: false })
                        .key("F")
                        .when(text.is_some()),
                    entry("Replace…", Icon::Pen, Command::Find { replace: true })
                        .key("R")
                        .when(text.is_some()),
                ],
                vec![entry("Rename…", Icon::Pen, Command::AskRename(item)).when(any_item)],
                vec![entry("Delete", Icon::Trash, Command::Delete(item)).when(any_item)],
            ],
        ),
        (
            "View",
            vec![
                vec![entry("Command palette", Icon::Search, Command::OpenFinder).key("K")],
                vec![
                    entry(
                        "Items",
                        Icon::Check,
                        Command::ShowSidebar(SidebarView::Items),
                    ),
                    entry(
                        "Components",
                        Icon::Columns,
                        Command::ShowSidebar(SidebarView::Components),
                    ),
                ],
                vec![
                    entry("Toggle sidebar", Icon::Left, Command::ToggleSidebar).key("B"),
                    entry("Toggle log", Icon::Bottom, Command::ToggleLog).key("J"),
                    entry("Toggle details", Icon::Right, Command::ToggleDetails).key("I"),
                ],
                vec![entry("Switch theme", Icon::Sun, Command::SwitchTheme)],
            ],
        ),
        (
            "Help",
            vec![vec![
                entry(
                    "Component gallery",
                    Icon::Columns,
                    Command::Show(Page::Controls),
                ),
                entry("About", Icon::Info, Command::AskAbout),
            ]],
        ),
    ]
}

/// Room for the buttons macOS puts into the corner of the window.
fn corner(ui: &Ui) -> f32 {
    let fullscreen = ui.input(|input| input.viewport().fullscreen.unwrap_or(false));
    if cfg!(target_os = "macos") && !fullscreen {
        84.0
    } else {
        12.0
    }
}

pub(crate) fn show(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    let rect = ui.max_rect();
    if cfg!(target_os = "macos") {
        // The system's own title bar is hidden behind this one.
        let handle = ui.interact(rect, ui.scope_id().with("handle"), Sense::click_and_drag());
        if handle.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        } else if handle.double_clicked() {
            let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
            let command = ViewportCommand::Maximized(!maximized);
            ui.ctx().send_viewport_cmd(command);
        }
    }
    let center = rect.center().y;
    let mut left = rect.left() + corner(ui);
    let (pane, lamp, dot) = (colors().muted, colors().lamp_line, colors().pane);
    icons::logo(ui.painter(), pos2(left + 9.0, center), pane, lamp, dot);
    left += 26.0;
    // In narrow windows the name gives way first, then the search.
    if rect.width() > 800.0 {
        let at = pos2(left, center);
        let font = theme::semibold(theme::BODY);
        let align = Align2::LEFT_CENTER;
        let name = widgets::line(ui, at, align, APP_NAME, font, colors().text, 160.0);
        left = name.right() + 8.0;
    }
    let left = menu_bar(ui, app, left, commands);
    let right = switches(ui, app, commands);

    // In the middle of the window if there is room, else of what is left.
    let width = (right - left - 24.0).min(420.0);
    if width > 60.0 {
        let half = width / 2.0;
        let middle = rect.center().x;
        let middle = middle.clamp(left + 12.0 + half, right - 12.0 - half);
        let place = Rect::from_center_size(pos2(middle, center), vec2(width, 30.0));
        if search(ui, place) {
            commands.push(Command::OpenFinder);
        }
    }
}

/// Returns where the menus end.
fn menu_bar(ui: &mut Ui, app: &App, left: f32, commands: &mut Vec<Command>) -> f32 {
    let rect = ui.max_rect();
    let place = Rect::from_min_max(pos2(left, rect.top()), pos2(left + 260.0, rect.bottom()));
    let builder = egui::UiBuilder::new().id_salt("menus").max_rect(place);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.scope_builder(builder.layout(layout), |ui| {
        let menus = |ui: &mut Ui| {
            ui.set_min_size(egui::Vec2::ZERO);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding = vec2(8.0, 4.0);
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
            widgets.inactive.bg_stroke = Stroke::NONE;
            widgets.inactive.fg_stroke.color = colors().muted;
            for state in [&mut widgets.hovered, &mut widgets.open, &mut widgets.active] {
                state.weak_bg_fill = colors().control_hover;
            }
            let mut right = left;
            for (name, groups) in menus(app) {
                let button = Button::new(name).corner_radius(theme::ROW_RADIUS);
                let (response, _) = egui::containers::menu::MenuButton::from_button(button)
                    .ui(ui, |ui| menu(ui, groups, commands));
                right = response.rect.right();
            }
            right
        };
        MenuBar::new().ui(ui, menus).inner
    })
    .inner
}

fn menu(ui: &mut Ui, groups: Vec<Vec<Entry>>, commands: &mut Vec<Command>) {
    for (index, group) in groups.into_iter().enumerate() {
        if index > 0 {
            widgets::separator(ui);
        }
        for entry in group {
            let icon = Some(entry.icon);
            let item = widgets::menu_item(ui, entry.enabled, icon, entry.name, &entry.shortcut);
            if item.clicked() {
                commands.push(entry.command);
            }
        }
    }
}

/// From the right: settings, notifications, and the panes. Returns where they
/// begin.
fn switches(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) -> f32 {
    let rect = ui.max_rect();
    let mut right = rect.right() - 8.0;
    let mut place = |ui: &mut Ui, name: &str, add: &mut dyn FnMut(&mut Ui)| {
        let center = pos2(right - 15.0, rect.center().y);
        let place = Rect::from_center_size(center, vec2(30.0, 28.0));
        right = place.left() - 2.0;
        let builder = egui::UiBuilder::new().id_salt(name).max_rect(place);
        ui.scope_builder(builder, |ui| add(ui));
    };
    let hint = |name: &str, key: &str| format!("{name}  {}", shortcut(key));
    place(ui, "settings", &mut |ui| {
        if widgets::icon_button(ui, Icon::Gear, &hint("Settings", ",")).clicked() {
            commands.push(Command::AskSettings);
        }
    });
    place(ui, "bell", &mut |ui| notices::bell(ui, app, commands));
    let sidebar = app.sidebar_shown();
    for (icon, name, key, on, command) in [
        (
            Icon::Right,
            "Toggle details",
            "I",
            app.layout.details,
            Command::ToggleDetails,
        ),
        (
            Icon::Bottom,
            "Toggle log",
            "J",
            app.layout.log,
            Command::ToggleLog,
        ),
        (
            Icon::Left,
            "Toggle sidebar",
            "B",
            sidebar,
            Command::ToggleSidebar,
        ),
    ] {
        place(ui, name, &mut |ui| {
            if widgets::toggle_button(ui, icon, &hint(name, key), on).clicked() {
                commands.push(command.clone());
            }
        });
    }
    right
}

/// Looks like a field, and opens the command palette.
fn search(ui: &Ui, rect: Rect) -> bool {
    let name = "Search or run a command";
    let response = ui.interact(rect, ui.scope_id().with("search"), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let border = if response.has_focus() {
        colors().lamp_line
    } else if response.hovered() {
        colors().float_border
    } else {
        colors().border
    };
    let painter = ui.painter();
    let stroke = Stroke::new(1.0, border);
    let radius = theme::CONTROL_RADIUS;
    painter.rect(rect, radius, colors().raise, stroke, StrokeKind::Inside);
    let center = rect.center().y;
    let muted = colors().muted;
    let at = pos2(rect.left() + 17.0, center);
    icons::paint(painter, at, 15.0, Icon::Search, muted);
    let key = shortcut("K");
    let font = theme::sans(12.0);
    let hint = widgets::text_width(ui, &key, font.clone());
    let at = pos2(rect.right() - 10.0, center);
    widgets::line(ui, at, Align2::RIGHT_CENTER, &key, font, muted, hint + 1.0);
    let at = pos2(rect.left() + 33.0, center);
    let width = rect.width() - 33.0 - hint - 18.0;
    let font = theme::sans(theme::BODY);
    widgets::line(ui, at, Align2::LEFT_CENTER, name, font, muted, width);
    response.clicked()
}
