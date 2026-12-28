//! The window. Components show the app's state, edit the document in place, and
//! return commands for the rest; they never touch files themselves.
mod chart;
mod checklist;
mod details;
mod dialog;
mod editor;
mod finder;
pub(crate) mod gallery;
pub(crate) mod icons;
mod log;
mod notices;
mod sidebar;
mod status;
mod tabs;
pub(crate) mod theme;
mod title;
mod widgets;

use crate::{
    app::{App, Command, Page},
    storage::Layout,
};
use eframe::egui::{Pos2, Rect, Response, Ui, pos2};
use theme::{GUTTER, colors};

pub(crate) const TITLE_HEIGHT: f32 = 46.0;
const STATUS_HEIGHT: f32 = 30.0;
/// The narrowest a page can be shown.
const PAGE_WIDTH: f32 = 340.0;
const SIDEBAR: std::ops::RangeInclusive<f32> = 190.0..=420.0;
const DETAILS: std::ops::RangeInclusive<f32> = 230.0..=480.0;

fn within(width: f32, range: std::ops::RangeInclusive<f32>) -> f32 {
    width.clamp(*range.start(), *range.end())
}

/// Where the panes are.
#[derive(Debug)]
struct Panes {
    sidebar: Option<Rect>,
    page: Rect,
    details: Option<Rect>,
    log: Option<Rect>,
    /// The sidebar had to make room for the details.
    squeezed: bool,
}

/// Divide the space between the title bar and the status line. In a narrow
/// window the sidebar gives way to the details, which were opened on purpose.
fn arrange(space: Rect, layout: &Layout) -> Panes {
    let mut page = space;
    let sidebar_width = within(layout.sidebar_width, SIDEBAR);
    let details_width = within(layout.details_width, DETAILS);
    let details = layout.details.then(|| {
        let width = details_width.min(space.width() - PAGE_WIDTH - GUTTER);
        let pane = space.with_min_x(space.right() - width);
        page.max.x = pane.left() - GUTTER;
        pane
    });
    let squeezed = details.is_some() && page.width() - sidebar_width - GUTTER < PAGE_WIDTH;
    let sidebar = (layout.sidebar && !squeezed).then(|| {
        let width = sidebar_width.min(page.width() - PAGE_WIDTH - GUTTER);
        let pane = page.with_max_x(page.left() + width);
        page.min.x = pane.right() + GUTTER;
        pane
    });
    let log = layout.log.then(|| {
        let pane = page.with_min_y(page.bottom() - log_height(layout.log_height, space));
        page.max.y = pane.top() - GUTTER;
        pane
    });
    Panes {
        sidebar,
        page,
        details,
        log,
        squeezed,
    }
}

fn log_height(height: f32, space: Rect) -> f32 {
    height.clamp(90.0, space.height() * 0.7)
}

pub(crate) fn workbench(app: &mut App, ui: &mut Ui, commands: &mut Vec<Command>) {
    let ctx = ui.ctx().clone();
    theme::begin_frame(&ctx, &app.settings.appearance);
    dialog::show(app, &ctx, commands);
    finder::show(app, &ctx, commands);

    let window = ctx.content_rect();
    ui.set_clip_rect(window);
    ui.painter().rect_filled(window, 0.0, colors().canvas);
    let title = window.with_max_y(window.top() + TITLE_HEIGHT);
    let status = window.with_min_y(window.bottom() - STATUS_HEIGHT);
    let space = Rect::from_min_max(
        pos2(window.left() + GUTTER, title.bottom()),
        pos2(window.right() - GUTTER, status.top()),
    );
    let panes = arrange(space, &app.layout);
    app.squeezed = panes.squeezed;
    widgets::area(ui, "title", title, |ui| title::show(ui, app, commands));
    widgets::area(ui, "status", status, |ui| status::show(ui, app, commands));
    if let Some(rect) = panes.sidebar {
        widgets::pane(ui, "sidebar", rect, |ui| sidebar::show(ui, app, commands));
    }
    widgets::pane(ui, "page", panes.page, |ui| {
        tabs::show(ui, app, commands);
        page(ui, app, commands);
    });
    if let Some(rect) = panes.details {
        widgets::pane(ui, "details", rect, |ui| details::show(ui, app, commands));
    }
    if let Some(rect) = panes.log {
        widgets::pane(ui, "log", rect, |ui| log::show(ui, app, commands));
    }
    grips(ui, app, &panes, space, commands);
    notices::toasts(app, &ctx, commands);
}

fn page(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    match app.page() {
        Some(Page::Checklist) => checklist::show(ui, app, commands),
        Some(Page::File(id)) => {
            if let Some(file) = app.file_mut(id) {
                editor::show(ui, file, commands);
            }
        }
        Some(page) => gallery::show(ui, page, app, commands),
        None => {
            let text = "Pick a page at the left, or search for something to do.";
            widgets::empty(ui, "Nothing open", text, |ui| {
                if widgets::primary(ui, true, "Open the checklist").clicked() {
                    commands.push(Command::Show(Page::Checklist));
                }
                ui.add_space(8.0);
                if ui.button("Search").clicked() {
                    commands.push(Command::OpenFinder);
                }
            });
        }
    }
}

/// The gutters between the panes can be dragged.
fn grips(ui: &Ui, app: &mut App, panes: &Panes, space: Rect, commands: &mut Vec<Command>) {
    let usual = Layout::default();
    let layout = &mut app.layout;
    if let Some(pane) = panes.sidebar {
        let place = Rect::from_x_y_ranges(pane.right()..=pane.right() + GUTTER, pane.y_range());
        let grip = widgets::grip(ui, "sidebar", place, true);
        let width = &mut layout.sidebar_width;
        resize(&grip, width, usual.sidebar_width, commands, |at| {
            within(at.x - pane.left(), SIDEBAR)
        });
    }
    if let Some(pane) = panes.details {
        let place = Rect::from_x_y_ranges(pane.left() - GUTTER..=pane.left(), pane.y_range());
        let grip = widgets::grip(ui, "details", place, true);
        let width = &mut layout.details_width;
        resize(&grip, width, usual.details_width, commands, |at| {
            within(pane.right() - at.x, DETAILS)
        });
    }
    if let Some(pane) = panes.log {
        let place = Rect::from_x_y_ranges(pane.x_range(), pane.top() - GUTTER..=pane.top());
        let grip = widgets::grip(ui, "log", place, false);
        let height = &mut layout.log_height;
        resize(&grip, height, usual.log_height, commands, |at| {
            log_height(pane.bottom() - at.y, space)
        });
    }
}

/// Follow a grip; a double click goes back to the usual size.
fn resize(
    grip: &Response,
    size: &mut f32,
    usual: f32,
    commands: &mut Vec<Command>,
    at: impl Fn(Pos2) -> f32,
) {
    if grip.double_clicked() {
        *size = usual;
        commands.push(Command::KeepLayout);
    } else if grip.dragged()
        && let Some(pointer) = grip.interact_pointer_pos()
    {
        *size = at(pointer);
    } else if grip.drag_stopped() {
        commands.push(Command::KeepLayout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    #[test]
    fn panes_never_overlap_and_the_page_keeps_its_room() {
        // From the smallest window up, with every combination of panes.
        for width in (668..2000).step_by(37) {
            for shown in 0..8_u8 {
                let layout = Layout {
                    sidebar: shown & 1 > 0,
                    details: shown & 2 > 0,
                    log: shown & 4 > 0,
                    sidebar_width: 5000.0,
                    details_width: 5000.0,
                    log_height: 5000.0,
                };
                let space = Rect::from_min_size(pos2(6.0, 46.0), vec2(width as f32, 384.0));
                let panes = arrange(space, &layout);
                assert!(panes.page.width() >= PAGE_WIDTH - 0.01, "{width} {panes:?}");
                assert!(panes.page.height() >= 100.0, "{width} {panes:?}");
                assert_eq!(panes.details.is_some(), layout.details);
                let all = [panes.sidebar, Some(panes.page), panes.details, panes.log];
                let all: Vec<_> = all.into_iter().flatten().collect();
                for (index, a) in all.iter().enumerate() {
                    assert!(a.width() > 150.0 && space.contains_rect(*a), "{panes:?}");
                    for b in &all[index + 1..] {
                        assert!(!a.shrink(1.0).intersects(*b), "{width} {panes:?}");
                    }
                }
            }
        }
    }
}
