//! A text file: the editor, and the bar for finding and replacing above it.
use super::{
    icons::Icon,
    theme::{self, colors},
    widgets::{self, shortcut},
};
use crate::app::{
    Command,
    files::{Find, TextFile},
    notices::{Draft, Severity},
};
use eframe::egui::{
    self, Align, Align2, Id, Key, Layout, Margin, Modifiers, Response, Role, Sense, Stroke,
    StrokeKind, Ui, ViewportCommand, WidgetInfo, vec2,
};
use starter_editor::{Editor, Shown};

pub(super) fn show(ui: &mut Ui, file: &mut TextFile, commands: &mut Vec<Command>) {
    let id = Id::unique(("text-file", file.id));
    if file.find.is_some() {
        // Closes from the text too, once Escape has nothing else to do there.
        let in_text = ui.memory(|memory| memory.has_focus(id));
        let one_caret = file.buffer.selections().all().len() == 1;
        let escape =
            |ui: &Ui| ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if in_text && one_caret && escape(ui) {
            file.find = None;
        } else {
            find_bar(ui, file, commands);
        }
    }
    style(&mut file.editor);
    let shown = file.editor.show(ui, id, &mut file.buffer);
    marks(ui, file, &shown);
    // Now rather than before: the key or click that led here is not for the text.
    if std::mem::take(&mut file.focus) {
        shown.response.request_focus();
        ui.ctx().request_repaint();
    }
    menu(&shown.response, file, commands);
}

/// Everything that depends on the theme and the settings.
pub(super) fn style(editor: &mut Editor) {
    let (font, line_height) = theme::editor_text();
    editor.options.font = font;
    editor.options.line_height = line_height;
    editor.options.syntax = Some(colors().syntax);
}

/// Frames around everything that was found, as far as it can be seen.
fn marks(ui: &Ui, file: &mut TextFile, shown: &Shown) {
    let current = file.current();
    let found = file.found();
    let geometry = &shown.geometry;
    let first = geometry.byte_at(shown.clip.left_top());
    let last = geometry.byte_at(shown.clip.right_bottom());
    // The first row can begin left of the view.
    let start = found.partition_point(|range| range.end < first);
    let painter = ui.painter().with_clip_rect(shown.clip);
    for (index, range) in found.iter().enumerate().skip(start) {
        if range.start > last {
            break;
        }
        let width = if Some(index) == current { 2.0 } else { 1.0 };
        let stroke = Stroke::new(width, colors().lamp_line);
        for rect in geometry.ranges(range.clone(), shown.clip) {
            painter.rect_stroke(rect, 2.0, stroke, StrokeKind::Inside);
        }
    }
}

fn menu(response: &Response, file: &TextFile, commands: &mut Vec<Command>) {
    if response.secondary_clicked() {
        response.request_focus();
    }
    response.context_menu(|ui| {
        let item = |ui: &mut Ui, enabled, icon, name, key| {
            let item = widgets::menu_item(ui, enabled, icon, name, &shortcut(key));
            // These act on what has the keyboard, which the click has taken.
            item.clicked().then(|| response.request_focus()).is_some()
        };
        for (name, icon, key, command) in [
            ("Cut", None, "X", ViewportCommand::RequestCut),
            ("Copy", Some(Icon::Copy), "C", ViewportCommand::RequestCopy),
            ("Paste", None, "V", ViewportCommand::RequestPaste),
        ] {
            if item(ui, true, icon, name, key) {
                ui.ctx().send_viewport_cmd(command);
            }
        }
        widgets::separator(ui);
        let (undo, redo) = (file.buffer.can_undo(), file.buffer.can_redo());
        if item(ui, undo, Some(Icon::Undo), "Undo", "Z") {
            commands.push(Command::Undo);
        }
        if item(ui, redo, Some(Icon::Redo), "Redo", "Shift+Z") {
            commands.push(Command::Redo);
        }
        widgets::separator(ui);
        if item(ui, true, Some(Icon::Search), "Find…", "F") {
            commands.push(Command::Find { replace: false });
        }
    });
}

/// What was done in the bar.
#[derive(Default)]
struct Done {
    changed: bool,
    next: bool,
    previous: bool,
    replace: bool,
    replace_all: bool,
    close: bool,
}

fn find_bar(ui: &mut Ui, file: &mut TextFile, commands: &mut Vec<Command>) {
    let count = file.found().len();
    let current = file.current();
    let Some(find) = &mut file.find else {
        return;
    };
    let summary = match (current, count) {
        _ if find.text.is_empty() => String::new(),
        (_, 0) => "No results".into(),
        (Some(index), _) => format!("{} of {count}", index + 1),
        (None, _) => format!("{count} found"),
    };
    let bar = egui::Frame::new().inner_margin(Margin::symmetric(8, 6));
    let bar = bar.show(ui, |ui| {
        let mut done = Done::default();
        search_row(ui, find, count > 0, &summary, &mut done);
        if find.replace {
            ui.add_space(6.0);
            replace_row(ui, find, count > 0, &mut done);
        }
        done
    });
    let edge = bar.response.rect;
    let line = Stroke::new(1.0, colors().border);
    ui.painter().hline(edge.x_range(), edge.bottom(), line);
    let done = bar.inner;
    if done.changed {
        file.find_here();
    }
    if done.next {
        file.find_next();
    }
    if done.previous {
        file.find_previous();
    }
    if done.replace {
        file.replace();
    }
    if done.replace_all {
        let count = file.replace_all();
        let places = if count == 1 { "place" } else { "places" };
        let text = format!("Replaced in {count} {places}");
        let draft = Draft::new(Severity::Success, text);
        commands.push(Command::Post(Box::new(draft)));
    }
    if done.close {
        file.find = None;
        file.focus = true;
    }
}

/// A field that leaves room for the buttons after it.
fn bar_field(ui: &mut Ui, buttons: f32, field: impl FnOnce(&mut Ui) -> Response) -> Response {
    let size = vec2(ui.available_width() - buttons, theme::CONTROL_HEIGHT);
    let layout = Layout::left_to_right(Align::Center);
    let response = ui.allocate_ui_with_layout(size, layout, field).inner;
    ui.add_space(6.0);
    response
}

/// Enter goes on without taking the keyboard away, as it does for other fields.
fn entered(ui: &Ui, field: &Response) -> bool {
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if entered {
        field.request_focus();
    }
    entered
}

fn escaped(ui: &Ui, field: &Response) -> bool {
    field.lost_focus() && ui.input(|input| input.key_pressed(Key::Escape))
}

fn search_row(ui: &mut Ui, find: &mut Find, any: bool, summary: &str, done: &mut Done) {
    let before = (find.text.clone(), find.options);
    widgets::row(ui, theme::CONTROL_HEIGHT, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let field = bar_field(ui, 220.0, |ui| {
            widgets::search_field(ui, "Find in the text", &mut find.text)
        });
        if std::mem::take(&mut find.focus) {
            field.request_focus();
            select_all(ui, &field, &find.text);
        }
        if entered(ui, &field) {
            let back = ui.input(|input| input.modifiers.shift);
            done.previous |= back;
            done.next |= !back;
        }
        done.close |= escaped(ui, &field);
        let options = &mut find.options;
        for (icon, name, on) in [
            (Icon::Case, "Match case", &mut options.match_case),
            (Icon::Word, "Whole word", &mut options.whole_word),
        ] {
            if widgets::toggle_button(ui, icon, name, *on).clicked() {
                *on = !*on;
            }
        }
        let (rect, response) = ui.allocate_exact_size(vec2(68.0, 22.0), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Status, true, summary));
        let font = theme::sans(12.0);
        let (align, ink) = (Align2::CENTER_CENTER, colors().muted);
        widgets::line(ui, rect.center(), align, summary, font, ink, rect.width());
        ui.add_enabled_ui(any, |ui| {
            done.previous |= widgets::small_icon(ui, Icon::Up, "Previous result").clicked();
            done.next |= widgets::small_icon(ui, Icon::Down, "Next result").clicked();
        });
        done.close |= widgets::small_icon(ui, Icon::Cross, "Close search").clicked();
    });
    done.changed = before != (find.text.clone(), find.options);
}

fn replace_row(ui: &mut Ui, find: &mut Find, any: bool, done: &mut Done) {
    let (one, all) = ("Replace", "Replace all");
    let button = |text| widgets::text_width(ui, text, theme::medium(theme::BODY)) + 24.0;
    let buttons = 12.0 + button(one) + 6.0 + button(all);
    widgets::row(ui, theme::CONTROL_HEIGHT, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let field = bar_field(ui, buttons, |ui| {
            widgets::field(ui, "Replace with", &mut find.with, "Replace with")
        });
        done.replace |= entered(ui, &field) && any;
        done.close |= escaped(ui, &field);
        ui.add_enabled_ui(any, |ui| {
            done.replace |= ui.button(one).clicked();
            done.replace_all |= ui.button(all).clicked();
        });
    });
}

/// So that typing replaces what was looked for before.
fn select_all(ui: &Ui, field: &Response, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    let mut state = egui::TextEdit::load_state(ui.ctx(), field.id).unwrap_or_default();
    let end = CCursor::new(text.chars().count());
    let all = CCursorRange::two(CCursor::new(0), end);
    state.cursor.set_char_range(Some(all));
    state.store(ui.ctx(), field.id);
}
