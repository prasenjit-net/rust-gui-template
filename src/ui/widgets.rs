//! Controls and layout helpers used all over the window. Each of them paints
//! hover, focus and disabled states from the theme, and names itself for screen
//! readers. Look here before drawing something of your own.
use super::{
    icons::{self, Icon},
    theme::{self, colors},
};
use eframe::egui::{
    self, Align, Align2, Color32, ComboBox, CornerRadius, CursorIcon, FontId, Id, Layout, Popup,
    Pos2, Rect, Response, RichText, Role, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, text::LayoutJob, vec2,
};

/// How strong the color of a badge is behind its text.
pub(crate) const TINT: f32 = 0.14;

/// Paint one line of text, cut off at `width`. Returns the space it takes.
pub(crate) fn line(
    ui: &Ui,
    at: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Rect {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let rect = align.anchor_size(at, galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

pub(crate) fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    let job = LayoutJob::simple_singleline(text.to_owned(), font, Color32::PLACEHOLDER);
    ui.fonts_mut(|fonts| fonts.layout_job(job)).size().x
}

/// How a shortcut is written on this platform.
pub(crate) fn shortcut(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{}", key.replace("Shift+", "⇧"))
    } else {
        format!("Ctrl+{key}")
    }
}

/// Name a control that shows no label of its own, for screen readers.
pub(crate) fn named(response: Response, name: &str) -> Response {
    response
        .ctx
        .accesskit_node_builder(response.id, |node| node.set_label(name));
    response
}

// ----- Layout -----

/// A child that fills a part of the window.
pub(crate) fn area<R>(
    ui: &mut Ui,
    name: &str,
    rect: Rect,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let builder = UiBuilder::new()
        .id_salt(name)
        .max_rect(rect)
        .layout(Layout::top_down(Align::Min));
    let mut child = ui.new_child(builder);
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    content(&mut child)
}

/// A rounded pane. Its edge warms up while the keyboard is in it.
pub(crate) fn pane<R>(
    ui: &mut Ui,
    name: &str,
    rect: Rect,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let radius = theme::PANE_RADIUS;
    ui.painter().rect_filled(rect, radius, colors().pane);
    let result = area(ui, name, rect, content);
    // Content that fills the pane would square off its corners.
    let corner = Stroke::new(f32::from(radius) / 2.0, colors().canvas);
    let painter = ui.painter_at(rect);
    painter.rect_stroke(rect, radius, corner, StrokeKind::Outside);
    // Reading a response also ends its focus after a click elsewhere. In that
    // frame, something may have just been given the keyboard because of the click.
    let clicked = ui.input(|input| input.pointer.any_click() || input.pointer.any_pressed());
    let known = ui.scope_id().with((name, "focused"));
    if !clicked {
        let focused = ui
            .memory(|memory| memory.focused())
            .and_then(|id| ui.ctx().read_response(id))
            .is_some_and(|focus| {
                focus.layer_id == ui.layer_id() && rect.contains(focus.interact_rect.center())
            });
        ui.data_mut(|data| data.insert_temp(known, focused));
    }
    let focused = ui.data(|data| data.get_temp(known)).unwrap_or(false);
    let edge = if focused {
        colors().border.lerp_to_gamma(colors().lamp_line, 0.48)
    } else {
        colors().border
    };
    painter.rect_stroke(rect, radius, Stroke::new(1.0, edge), StrokeKind::Inside);
    result
}

/// A row of a given height, laid out from its left.
pub(crate) fn row<R>(ui: &mut Ui, height: f32, content: impl FnOnce(&mut Ui) -> R) -> R {
    let size = vec2(ui.available_width(), height);
    let layout = Layout::left_to_right(Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_size(size);
        content(ui)
    })
    .inner
}

/// Fill the rest of a [`row`] from its right.
pub(crate) fn rest<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(Layout::right_to_left(Align::Center), content)
        .inner
}

/// The title of a pane, with its actions at the right edge. They are placed
/// first, so a long title never pushes them out of view.
pub(crate) fn panel_header(ui: &mut Ui, title: &str, actions: impl FnOnce(&mut Ui)) {
    row(ui, 38.0, |ui| {
        let left = ui.max_rect().left() + 13.0;
        rest(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(6.0);
            actions(ui);
            let at = pos2(left, ui.max_rect().center().y);
            let width = ui.cursor().right() - left - 6.0;
            let font = theme::semibold(theme::BODY);
            line(
                ui,
                at,
                Align2::LEFT_CENTER,
                title,
                font,
                colors().text,
                width,
            );
        });
    });
}

/// A name and an explanation at the left, and the control at the right.
pub(crate) fn setting<R>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    control: impl FnOnce(&mut Ui) -> R,
) -> R {
    let result = ui
        .horizontal(|ui| {
            let width = (ui.available_width() * 0.5).max(150.0);
            ui.allocate_ui_with_layout(vec2(width, 40.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                ui.add_space(4.0);
                ui.label(RichText::new(name).font(theme::medium(theme::BODY)));
                ui.add_space(1.0);
                ui.label(RichText::new(help).small().color(colors().muted));
            });
            rest(ui, control)
        })
        .inner;
    separator(ui);
    result
}

/// Says why there is nothing here, and what to do about it.
pub(crate) fn empty(ui: &mut Ui, title: &str, text: &str, buttons: impl FnOnce(&mut Ui)) {
    let height = ui.available_height();
    ui.vertical_centered(|ui| {
        ui.add_space((height * 0.38 - 34.0).max(12.0));
        // Never wider than a narrow pane, where the text has to wrap.
        ui.set_max_width((ui.available_width() - 28.0).clamp(0.0, 380.0));
        ui.label(RichText::new(title).font(theme::semibold(theme::TITLE)));
        ui.add_space(5.0);
        ui.label(RichText::new(text).color(colors().muted));
        ui.add_space(14.0);
        buttons(ui);
    });
}

/// A border that can be dragged. `rect` is where it can be grabbed.
pub(crate) fn grip(ui: &Ui, name: &str, rect: Rect, upright: bool) -> Response {
    let id = Id::unique(("grip", name));
    let icon = if upright {
        CursorIcon::ResizeHorizontal
    } else {
        CursorIcon::ResizeVertical
    };
    let response = ui
        .interact(rect, id, Sense::click_and_drag())
        .on_hover_and_drag_cursor(icon);
    let on = response.hovered() || response.dragged();
    let time = theme::motion(0.12);
    let shown = ui.ctx().animate_bool_with_time(id, on, time);
    if shown > 0.0 {
        let size = if upright {
            vec2(2.0, rect.height() - 24.0)
        } else {
            vec2(rect.width() - 24.0, 2.0)
        };
        let bar = Rect::from_center_size(rect.center(), size);
        let color = colors().lamp_line.gamma_multiply(shown);
        ui.painter().rect_filled(bar, 1.0, color);
    }
    response
}

/// The width of what fills a menu. A menu is as wide as its widest entry, which
/// egui finds out in a first pass that is not shown.
fn menu_width(ui: &Ui) -> f32 {
    if ui.is_sizing_pass() {
        0.0
    } else {
        ui.available_width()
    }
}

/// A thin line with a little space around it.
pub(crate) fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(menu_width(ui), 11.0), Sense::hover());
    let stroke = Stroke::new(1.0, colors().border);
    ui.painter().hline(rect.x_range(), rect.center().y, stroke);
}

// ----- Marks -----

/// The mark under the active one of several tabs.
pub(crate) fn underline(ui: &Ui, center: Pos2, width: f32) {
    let mark = Rect::from_center_size(center, vec2(width, 2.0));
    ui.painter().rect_filled(mark, 1.0, colors().lamp_line);
}

/// The dot that means "waiting for you", such as unsaved changes.
pub(crate) fn lamp_dot(ui: &Ui, center: Pos2) {
    let glow = colors().lamp.gamma_multiply(0.18);
    ui.painter().circle_filled(center, 6.5, glow);
    ui.painter().circle_filled(center, 4.0, colors().lamp);
}

/// The arrow of something that opens, turning as it does.
pub(crate) fn caret(ui: &Ui, center: Pos2, id: Id, open: bool, color: Color32) {
    let time = theme::motion(0.12);
    let turn = ui.ctx().animate_bool_with_time(id, open, time) * std::f32::consts::FRAC_PI_2;
    let turned = egui::emath::Rot2::from_angle(turn);
    let points = [vec2(-1.7, -3.2), vec2(1.7, 0.0), vec2(-1.7, 3.2)];
    ui.painter().add(egui::Shape::line(
        points.map(|point| center + turned * point).to_vec(),
        Stroke::new(1.3, color),
    ));
}

/// A label on a tinted background, for a state.
pub(crate) fn badge(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let font = theme::medium(theme::SMALL);
    let size = vec2(text_width(ui, text, font.clone()) + 14.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    let painter = ui.painter();
    painter.rect_filled(rect, 5.0, color.gamma_multiply(TINT));
    let center = rect.center();
    line(ui, center, Align2::CENTER_CENTER, text, font, color, size.x);
    response
}

/// A count in a pill around `center`. Nothing for zero, `99+` beyond two digits.
pub(crate) fn count_badge(ui: &Ui, center: Pos2, count: usize) {
    if count == 0 {
        return;
    }
    let text = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let font = theme::medium(10.0);
    let width = (text_width(ui, &text, font.clone()) + 9.0).max(16.0);
    let rect = Rect::from_center_size(center, vec2(width, 16.0));
    ui.painter().rect_filled(rect, 8.0, colors().over);
    let align = Align2::CENTER_CENTER;
    line(ui, center, align, &text, font, colors().text, width);
}

/// How far something is, from 0 to 1.
pub(crate) fn progress(ui: &mut Ui, name: &str, share: f32, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let percent = format!("{name}: {:.0}%", share * 100.0);
    response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, &percent));
    ui.painter().rect_filled(rect, 3.0, colors().over);
    if share > 0.0 {
        let time = theme::motion(0.15);
        let share = ui.ctx().animate_value_with_time(response.id, share, time);
        let done = rect.with_max_x(rect.left() + (rect.width() * share.min(1.0)).max(6.0));
        let color = if share >= 1.0 {
            colors().success
        } else {
            colors().info
        };
        ui.painter().rect_filled(done, 3.0, color);
    }
    response.on_hover_text(percent)
}

// ----- Buttons -----

/// The ring around a control that the keyboard is on. A click does not show it.
fn focus_ring(ui: &Ui, rect: Rect, radius: impl Into<CornerRadius>, response: &Response) {
    if response.has_focus() && !response.is_pointer_button_down_on() {
        let ring = Stroke::new(1.5, colors().lamp_line);
        let painter = ui.painter();
        painter.rect_stroke(rect, radius, ring, StrokeKind::Inside);
    }
}

/// What is behind an icon button in each of its states.
fn control_background(ui: &Ui, rect: Rect, response: &Response, on: bool) {
    let radius = theme::CONTROL_RADIUS;
    let painter = ui.painter();
    if on {
        let edge = Stroke::new(1.0, colors().control_on_edge);
        painter.rect(rect, radius, colors().control_on, edge, StrokeKind::Inside);
    }
    if response.is_pointer_button_down_on() {
        painter.rect_filled(rect, radius, colors().control_pressed);
    } else {
        let id = response.id.with("hover");
        let hovered = response.enabled() && response.hovered();
        let time = theme::motion(0.12);
        let shown = ui.ctx().animate_bool_with_time(id, hovered, time);
        let fill = colors().control_hover.gamma_multiply(shown);
        painter.rect_filled(rect, radius, fill);
    }
    focus_ring(ui, rect, radius, response);
}

/// A button that is only an icon, named by `action` for the tooltip and screen
/// readers.
pub(crate) fn icon_button(ui: &mut Ui, icon: Icon, action: &str) -> Response {
    sized_icon(ui, vec2(30.0, 28.0), 16.0, icon, action, false)
}

/// An icon that is lit while what it stands for is on.
pub(crate) fn toggle_button(ui: &mut Ui, icon: Icon, action: &str, on: bool) -> Response {
    sized_icon(ui, vec2(30.0, 28.0), 16.0, icon, action, on)
}

/// Smaller, for use inside rows and headers.
pub(crate) fn small_icon(ui: &mut Ui, icon: Icon, action: &str) -> Response {
    sized_icon(ui, vec2(24.0, 24.0), 14.0, icon, action, false)
}

fn sized_icon(
    ui: &mut Ui,
    size: Vec2,
    icon_size: f32,
    icon: Icon,
    action: &str,
    on: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, action));
    control_background(ui, rect, &response, on);
    let color = if !enabled {
        colors().disabled
    } else if on {
        colors().lamp_text
    } else if response.hovered() || response.has_focus() {
        colors().text
    } else {
        colors().muted
    };
    icons::paint(ui.painter(), rect.center(), icon_size, icon, color);
    response.on_hover_text(action)
}

/// The one thing to do here. At most one in a view or dialog.
pub(crate) fn primary(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    filled(ui, enabled, text, colors().accent, colors().on_accent)
}

/// Destroys something that cannot be brought back.
pub(crate) fn danger(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    filled(ui, enabled, text, colors().danger, colors().on_danger)
}

fn filled(ui: &mut Ui, enabled: bool, text: &str, fill: Color32, ink: Color32) -> Response {
    let text = RichText::new(text).font(theme::semibold(theme::BODY));
    if !enabled {
        // Neutral: a faded color would still look like an invitation.
        return ui.add_enabled(false, egui::Button::new(text));
    }
    let button = egui::Button::new(text.color(ink)).fill(fill);
    let response = ui.add(button.stroke(Stroke::NONE));
    if response.hovered() {
        let shade = colors().control_hover;
        ui.painter()
            .rect_filled(response.rect, theme::CONTROL_RADIUS, shade);
    }
    if response.has_focus() {
        // Yellow would hardly show on the fill; the ring lies outside of it.
        let ring = Stroke::new(1.5, colors().lamp_line);
        let radius = theme::CONTROL_RADIUS + 2;
        ui.painter()
            .rect_stroke(response.rect.expand(2.0), radius, ring, StrokeKind::Outside);
    }
    response
}

// ----- Choices -----

/// The square of a checkbox, filled while on.
pub(crate) fn tick(ui: &Ui, center: Pos2, on: bool, response: &Response) {
    let painter = ui.painter();
    let square = Rect::from_center_size(center, vec2(16.0, 16.0));
    if on {
        painter.rect_filled(square, 4.0, colors().accent);
        let points = [vec2(-3.8, 0.2), vec2(-1.1, 2.9), vec2(4.0, -2.8)];
        let points = points.map(|point| center + point).to_vec();
        let stroke = Stroke::new(1.8, colors().on_accent);
        painter.add(egui::Shape::line(points, stroke));
    } else {
        let color = if response.hovered() {
            colors().text
        } else {
            colors().checkbox
        };
        let edge = Stroke::new(1.0, color);
        painter.rect_stroke(square, 4.0, edge, StrokeKind::Inside);
    }
    focus_ring(ui, square.expand(3.0), 6.0, response);
}

/// A checkbox with its text: something to include, or that is done.
pub(crate) fn checkbox(ui: &mut Ui, on: &mut bool, text: &str) -> Response {
    let size = vec2(16.0, 16.0);
    labeled(
        ui,
        on,
        text,
        Role::CheckBox,
        size,
        |ui, rect, on, response| {
            tick(ui, rect.center(), on, response);
        },
    )
}

/// A switch with its text: something that takes effect at once.
pub(crate) fn switch(ui: &mut Ui, on: &mut bool, text: &str) -> Response {
    let size = vec2(30.0, 17.0);
    labeled(
        ui,
        on,
        text,
        Role::Switch,
        size,
        |ui, track, on, response| {
            let time = theme::motion(0.12);
            let id = response.id.with("switch");
            let moved = ui.ctx().animate_bool_with_time(id, on, time);
            let edge = if on {
                colors().accent
            } else {
                colors().checkbox
            };
            let fill = colors().raise.lerp_to_gamma(colors().accent, moved);
            let painter = ui.painter();
            let stroke = Stroke::new(1.0, edge);
            painter.rect(track, 9.0, fill, stroke, StrokeKind::Inside);
            let ends = track.shrink(track.height() / 2.0);
            let center = pos2(egui::lerp(ends.x_range(), moved), track.center().y);
            let knob = if on {
                colors().on_accent
            } else {
                colors().muted
            };
            painter.circle_filled(center, 5.5, knob);
            focus_ring(ui, track.expand(3.0), 11.0, response);
        },
    )
}

/// A mark of the given size with a text next to it; both can be clicked.
fn labeled(
    ui: &mut Ui,
    on: &mut bool,
    text: &str,
    role: Role,
    mark: Vec2,
    paint: impl FnOnce(&Ui, Rect, bool, &Response),
) -> Response {
    const GAP: f32 = 9.0;
    let font = theme::sans(theme::BODY);
    let width = mark.x + GAP + text_width(ui, text, font.clone()) + 1.0;
    let size = vec2(width.min(ui.available_width()), 26.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(role, enabled, *on, text));
    let left = rect.left_center();
    let place = Rect::from_center_size(left + vec2(mark.x / 2.0, 0.0), mark);
    paint(ui, place, *on, &response);
    let color = if enabled {
        colors().text
    } else {
        colors().disabled
    };
    let at = left + vec2(mark.x + GAP, 0.0);
    let width = size.x - mark.x - GAP;
    line(ui, at, Align2::LEFT_CENTER, text, font, color, width);
    response
}

/// Pick one of a few short values, side by side. Returns whether it changed.
pub(crate) fn segmented<T: Clone + PartialEq>(
    ui: &mut Ui,
    current: &mut T,
    options: &[(T, &str)],
) -> bool {
    let font = theme::medium(12.5);
    let widths: Vec<_> = options
        .iter()
        .map(|(_, name)| text_width(ui, name, font.clone()) + 22.0)
        .collect();
    let size = vec2(widths.iter().sum::<f32>() + 4.0, theme::CONTROL_HEIGHT);
    let (rect, whole) = ui.allocate_exact_size(size, Sense::hover());
    let border = Stroke::new(1.0, colors().border);
    let radius = theme::CONTROL_RADIUS;
    let fill = colors().raise;
    ui.painter()
        .rect(rect, radius, fill, border, StrokeKind::Inside);
    let enabled = ui.is_enabled();
    let mut changed = false;
    let mut left = rect.left() + 2.0;
    for ((value, name), width) in options.iter().zip(widths) {
        let part = Rect::from_min_size(pos2(left, rect.top() + 2.0), vec2(width, size.y - 4.0));
        left += width;
        let response = ui.interact(part, whole.id.with(*name), Sense::click());
        let on = current == value;
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, on, *name));
        if on {
            let fill = colors().over;
            ui.painter().rect_filled(part, theme::ROW_RADIUS, fill);
        }
        focus_ring(ui, part, theme::ROW_RADIUS, &response);
        let color = match (enabled, on || response.hovered()) {
            (false, _) => colors().disabled,
            (true, true) => colors().text,
            (true, false) => colors().muted,
        };
        let center = part.center();
        let align = Align2::CENTER_CENTER;
        line(ui, center, align, name, font.clone(), color, width);
        if response.clicked() && !on {
            *current = value.clone();
            changed = true;
        }
    }
    changed
}

/// Underlined headings to switch between sections. A heading's second part is
/// a short remark, such as a count.
pub(crate) fn sections<T: Copy + PartialEq>(
    ui: &mut Ui,
    current: &mut T,
    sections: &[(T, &str, String)],
) {
    ui.spacing_mut().item_spacing.x = 2.0;
    for (section, name, remark) in sections {
        let on = current == section;
        let name_font = theme::medium(theme::BODY);
        let remark_font = theme::sans(theme::SMALL);
        let name_width = text_width(ui, name, name_font.clone());
        let remark_width = match remark.is_empty() {
            true => 0.0,
            false => 6.0 + text_width(ui, remark, remark_font.clone()),
        };
        let size = vec2(20.0 + name_width + remark_width, 34.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, *name));
        focus_ring(ui, rect.shrink(3.0), theme::ROW_RADIUS, &response);
        let color = if on || response.hovered() {
            colors().text
        } else {
            colors().muted
        };
        let at = rect.left_center() + vec2(10.0, 0.0);
        let align = Align2::LEFT_CENTER;
        line(ui, at, align, name, name_font, color, size.x);
        let at = at + vec2(name_width + 6.0, 0.5);
        let faint = colors().muted;
        line(ui, at, align, remark, remark_font, faint, size.x);
        if on {
            let at = pos2(rect.left() + 10.0 + name_width / 2.0, rect.bottom() - 2.0);
            underline(ui, at, name_width.min(22.0));
        }
        if response.clicked() {
            *current = *section;
        }
    }
}

/// Pick one of many values from a list. Returns whether it changed.
pub(crate) fn choice<T: Clone + PartialEq>(
    ui: &mut Ui,
    name: &str,
    current: &mut T,
    options: &[(T, &str)],
) -> bool {
    let shown = options.iter().find(|(value, _)| value == current);
    let mut changed = false;
    let shown = ComboBox::from_id_salt(name)
        .width(150.0)
        .selected_text(shown.map_or("", |(_, name)| name))
        .icon(|ui, rect, visuals, _| {
            let color = visuals.fg_stroke.color;
            icons::paint(ui.painter(), rect.center(), 14.0, Icon::Down, color);
        })
        .show_ui(ui, |ui| {
            for (value, name) in options {
                let on = value == current;
                let (rect, response) = list_row(ui, name, on, Role::ListItem, Sense::click());
                let at = rect.left_center() + vec2(12.0, 0.0);
                let font = theme::sans(theme::BODY);
                let align = Align2::LEFT_CENTER;
                line(ui, at, align, name, font, colors().text, rect.width());
                if response.clicked() {
                    *current = value.clone();
                    changed = !on;
                    ui.close();
                }
            }
        });
    named(shown.response, name);
    changed
}

// ----- Fields -----

/// A field for one line of text, as wide as there is room.
pub(crate) fn field(ui: &mut Ui, name: &str, text: &mut String, hint: &str) -> Response {
    let edit = TextEdit::singleline(text)
        .margin(vec2(10.0, 5.0))
        .align(Align2::LEFT_CENTER)
        .desired_width(ui.available_width())
        .hint_text(RichText::new(hint).color(colors().muted));
    ringed(ui, name, |ui| ui.add(edit))
}

/// A field that hides what is typed.
pub(crate) fn password_field(ui: &mut Ui, name: &str, text: &mut String) -> Response {
    let edit = TextEdit::singleline(text)
        .password(true)
        .margin(vec2(10.0, 5.0))
        .align(Align2::LEFT_CENTER)
        .desired_width(ui.available_width());
    ringed(ui, name, |ui| ui.add(edit))
}

/// A field for longer text.
pub(crate) fn text_area(ui: &mut Ui, name: &str, text: &mut String, hint: &str) -> Response {
    let edit = TextEdit::multiline(text)
        .margin(vec2(10.0, 7.0))
        .desired_width(ui.available_width())
        .desired_rows(4)
        .hint_text(RichText::new(hint).color(colors().muted));
    ringed(ui, name, |ui| ui.add(edit))
}

/// A field that filters what is below it, with a button to empty it.
pub(crate) fn search_field(ui: &mut Ui, name: &str, text: &mut String) -> Response {
    let edit = TextEdit::singleline(text)
        .margin(egui::Margin {
            left: 30,
            right: 28,
            top: 5,
            bottom: 5,
        })
        .align(Align2::LEFT_CENTER)
        .desired_width(ui.available_width())
        .hint_text(RichText::new(name).color(colors().muted));
    let response = ringed(ui, name, |ui| ui.add(edit));
    let center = response.rect.left_center() + vec2(16.0, 0.0);
    icons::paint(ui.painter(), center, 14.0, Icon::Search, colors().muted);
    if !text.is_empty() {
        let center = response.rect.right_center() - vec2(15.0, 0.0);
        let place = Rect::from_center_size(center, vec2(22.0, 22.0));
        let clear = ui.interact(place, response.id.with("clear"), Sense::click());
        clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Clear"));
        control_background(ui, place, &clear, false);
        icons::paint(ui.painter(), center, 12.0, Icon::Cross, colors().muted);
        if clear.clicked() {
            text.clear();
        }
    }
    response
}

/// Fields show the keyboard with a yellow ring, like all other controls.
fn ringed(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let response = ui
        .scope(|ui| {
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, colors().border);
            add(ui)
        })
        .inner;
    if response.has_focus() {
        let ring = Stroke::new(1.0, colors().lamp_line);
        let radius = theme::CONTROL_RADIUS;
        let painter = ui.painter();
        painter.rect_stroke(response.rect, radius, ring, StrokeKind::Inside);
    }
    named(response, name)
}

// ----- Rows and menus -----

/// The background of a row in a list or tree: the hover fill, or the lamp and
/// its mark where you are. The caller paints the content.
pub(crate) fn list_row(
    ui: &mut Ui,
    name: &str,
    selected: bool,
    role: Role,
    sense: Sense,
) -> (Rect, Response) {
    let size = vec2(ui.available_width(), theme::row_height());
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::selected(role, true, selected, name));
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, theme::ROW_RADIUS, colors().active);
        let mark = Rect::from_min_max(
            pos2(rect.left(), rect.top() + rect.height() * 0.26),
            pos2(rect.left() + 3.0, rect.bottom() - rect.height() * 0.26),
        );
        painter.rect_filled(mark, 2.0, colors().lamp_line);
    } else if response.contains_pointer() {
        painter.rect_filled(rect, theme::ROW_RADIUS, colors().control_hover);
    }
    focus_ring(ui, rect, theme::ROW_RADIUS, &response);
    (rect, response)
}

/// The menu of a row, behind a button that shows up with the pointer and behind
/// a right click. Returns where the button starts.
pub(crate) fn row_menu(
    ui: &mut Ui,
    rect: Rect,
    row: &Response,
    name: &str,
    mut menu: impl FnMut(&mut Ui),
) -> f32 {
    let center = pos2(rect.right() - 17.0, rect.center().y);
    let place = Rect::from_center_size(center, vec2(24.0, 22.0));
    let button = ui.interact(place, row.id.with("more"), Sense::click());
    button.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, format!("More actions for {name}"))
    });
    let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&button));
    let shown = row.contains_pointer() || button.has_focus() || open;
    if shown {
        control_background(ui, place, &button, false);
        icons::paint(ui.painter(), center, 15.0, Icon::Dots, colors().muted);
    }
    Popup::menu(&button).show(&mut menu);
    Popup::context_menu(row)
        .id(row.id.with("context"))
        .show(&mut menu);
    place.left()
}

/// An entry of a menu.
pub(crate) fn menu_item(
    ui: &mut Ui,
    enabled: bool,
    icon: Option<Icon>,
    text: &str,
    shortcut: &str,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let font = theme::sans(theme::BODY);
    let keys = theme::sans(12.0);
    let width = text_width(ui, text, font.clone()) + text_width(ui, shortcut, keys.clone());
    let width = (width + 70.0).max(menu_width(ui)).max(190.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 29.0), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, text));
    if enabled && (response.hovered() || response.has_focus()) {
        let fill = colors().control_hover;
        ui.painter().rect_filled(rect, theme::ROW_RADIUS, fill);
    }
    let (ink, faint) = if enabled {
        (colors().text, colors().muted)
    } else {
        (colors().disabled, colors().disabled)
    };
    let center = rect.center().y;
    if let Some(icon) = icon {
        let at = pos2(rect.left() + 18.0, center);
        icons::paint(ui.painter(), at, 15.0, icon, faint);
    }
    let at = pos2(rect.left() + 36.0, center);
    line(ui, at, Align2::LEFT_CENTER, text, font, ink, width);
    let at = pos2(rect.right() - 10.0, center);
    line(ui, at, Align2::RIGHT_CENTER, shortcut, keys, faint, width);
    if response.clicked() {
        ui.close();
    }
    response
}
