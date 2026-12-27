//! Toasts, and the list of them under the bell. `app/notices.rs` decides what
//! pops up and for how long.
use super::{
    icons::{self, Icon},
    theme::{self, colors},
    widgets,
};
use crate::app::{
    App, Command,
    notices::{Notice, Severity},
};
use eframe::egui::{
    Align2, Area, Color32, Context, Id, Label, Margin, Order, Popup, PopupCloseBehavior, RichText,
    ScrollArea, Sense, Ui, pos2, vec2,
};

const WIDTH: f32 = 330.0;

pub(crate) fn icon(severity: Severity) -> Icon {
    match severity {
        Severity::Info => Icon::Info,
        Severity::Success => Icon::Check,
        Severity::Warning | Severity::Error => Icon::Warning,
    }
}

pub(crate) fn severity_color(severity: Severity) -> Color32 {
    match severity {
        Severity::Info => colors().info,
        Severity::Success => colors().success,
        Severity::Warning => colors().warning,
        Severity::Error => colors().error,
    }
}

/// What was done with a notice in this frame.
#[derive(Default)]
struct Used {
    acted: bool,
    dismissed: bool,
    /// It is pointed at or has the keyboard, so it must not leave.
    held: bool,
}

pub(crate) fn toasts(app: &mut App, ctx: &Context, commands: &mut Vec<Command>) {
    let now = ctx.input(|input| input.time);
    let toasts = app.notices.toasts(now);
    if toasts.is_empty() {
        return;
    }
    // At the bottom: the top of a page has its title and its main button.
    let offset = vec2(-14.0, -(super::STATUS_HEIGHT + 10.0));
    Area::new(Id::unique("toasts"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, offset)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for toast in &toasts {
                // Each keeps its ids while others come and go around it.
                let used = ui.push_id(toast.id, |ui| card(ui, toast, now)).inner;
                if used.dismissed {
                    app.notices.dismiss(toast.id);
                } else if used.acted {
                    commands.extend(app.notices.act(toast.id));
                } else if used.held {
                    app.notices.hold(toast.id, now);
                }
            }
        });
}

fn card(ui: &mut Ui, notice: &Notice, now: f64) -> Used {
    let time = theme::motion(0.18);
    let age = (now - notice.time) as f32;
    // A repeated message does not fade in again.
    if time > 0.0 && age < time && notice.count == 1 {
        ui.multiply_opacity((age / time).max(0.0));
        ui.ctx().request_repaint();
    }
    let mut used = Used::default();
    let frame = theme::floating(Margin::symmetric(12, 10));
    let card = frame.show(ui, |ui| {
        ui.set_width(WIDTH);
        ui.horizontal_top(|ui| {
            message(ui, notice, WIDTH - 60.0, &mut used);
            let close = widgets::small_icon(ui, Icon::Cross, "Dismiss");
            used.held |= close.has_focus();
            used.dismissed = close.clicked();
        });
    });
    used.held |= ui.rect_contains_pointer(card.response.rect);
    used
}

fn message(ui: &mut Ui, notice: &Notice, width: f32, used: &mut Used) {
    let (mark, _) = ui.allocate_exact_size(vec2(18.0, 24.0), Sense::hover());
    let color = severity_color(notice.severity);
    let at = mark.center();
    icons::paint(ui.painter(), at, 15.0, icon(notice.severity), color);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.set_width(width);
        ui.add_space(3.0);
        let mut text = notice.text.clone();
        if notice.count > 1 {
            text = format!("{text} (×{})", notice.count);
        }
        let title = RichText::new(text).font(theme::medium(theme::BODY));
        ui.add(Label::new(title).wrap());
        if !notice.detail.is_empty() {
            let detail = RichText::new(&notice.detail).color(colors().muted);
            ui.add(Label::new(detail).wrap());
        }
        if let Some((name, _)) = &notice.action {
            ui.add_space(5.0);
            let button = ui.button(*name);
            used.held |= button.has_focus();
            used.acted = button.clicked();
        }
    });
}

/// The bell in the title bar, with a dot while something is unread.
pub(crate) fn bell(ui: &mut Ui, app: &mut App, commands: &mut Vec<Command>) {
    let bell = widgets::icon_button(ui, Icon::Bell, "Notifications");
    if app.notices.unread() > 0 {
        let at = pos2(bell.rect.center().x + 6.0, bell.rect.center().y - 6.0);
        ui.painter().circle_filled(at, 4.5, colors().canvas);
        ui.painter().circle_filled(at, 3.0, colors().lamp);
    }
    Popup::menu(&bell)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(WIDTH + 14.0);
            app.notices.mark_read();
            let list: Vec<_> = app.notices.list().cloned().collect();
            if list.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("You’re all caught up").font(theme::medium(theme::BODY)),
                    );
                    ui.label(RichText::new("What pops up is kept here.").color(colors().muted));
                    ui.add_space(16.0);
                });
                return;
            }
            widgets::panel_header(ui, "Notifications", |ui| {
                if widgets::small_icon(ui, Icon::Trash, "Clear notifications").clicked() {
                    commands.push(Command::ClearNotices);
                    ui.close();
                }
            });
            ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                for notice in &list {
                    let mut used = Used::default();
                    ui.push_id(notice.id, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.add_space(8.0);
                            message(ui, notice, WIDTH - 40.0, &mut used);
                        });
                        ui.add_space(8.0);
                    });
                    if used.acted {
                        commands.extend(app.notices.act(notice.id));
                        ui.close();
                    }
                }
            });
        });
}
