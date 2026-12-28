//! The command palette: find something to open or to do by a few of its letters.
use super::{
    icons::{self, Icon},
    theme::{self, colors},
    title::{self, Entry},
    widgets,
};
use crate::app::{App, Command, Finder, Page};
use eframe::egui::{
    self, Align2, Area, Context, Id, Key, Modal, Modifiers, Response, RichText, Role, ScrollArea,
    Sense, Stroke, TextEdit, Ui, WidgetInfo, pos2, text::LayoutJob, vec2,
};

const ROW_HEIGHT: f32 = 34.0;

/// Something that can be found.
struct Hit {
    name: String,
    icon: Icon,
    /// Shown at the right.
    remark: String,
    command: Command,
}

impl From<Entry> for Hit {
    fn from(entry: Entry) -> Self {
        Self {
            name: entry.name.into(),
            icon: entry.icon,
            remark: entry.shortcut,
            command: entry.command,
        }
    }
}

/// The places in `text` of the letters of `search`, in this order; None if
/// some are missing.
fn matching(search: &str, text: &str) -> Option<Vec<usize>> {
    let mut letters = search.chars().flat_map(char::to_lowercase).peekable();
    let mut places = Vec::new();
    for (index, letter) in text.char_indices() {
        let Some(wanted) = letters.peek() else { break };
        if letter.to_lowercase().next() == Some(*wanted) {
            places.push(index);
            letters.next();
        }
    }
    letters.peek().is_none().then_some(places)
}

/// The places of the letters of `phrase` where it is written out in `text`.
fn phrase_in(phrase: &str, text: &str) -> Option<Vec<usize>> {
    let lower = text.to_lowercase();
    let start = lower.find(phrase)?;
    let places = text.char_indices().map(|(index, _)| index);
    let phrase = start..start + phrase.len();
    // A few letters change their length in lower case; then the places differ.
    (lower.len() == text.len()).then(|| places.filter(|place| phrase.contains(place)).collect())
}

/// What the text finds, best first, with the letters that matched.
fn find(app: &App, text: &str) -> Vec<(Hit, Vec<usize>)> {
    let phrase = text.trim().to_lowercase();
    let search: String = phrase.split_whitespace().collect();
    let mut hits = Vec::new();
    for page in [Page::Checklist].into_iter().chain(Page::GALLERY) {
        hits.push(Hit {
            name: page.name().into(),
            icon: page.icon(),
            remark: "Page".into(),
            command: Command::Show(page),
        });
    }
    for file in &app.files {
        hits.push(Hit {
            name: file.name(),
            icon: Icon::File,
            remark: "Open file".into(),
            command: Command::Show(Page::File(file.id)),
        });
    }
    let entries = title::menus(app).into_iter().flat_map(|(_, groups)| groups);
    let entries = entries.flatten().filter(|entry| entry.enabled);
    hits.extend(entries.map(Hit::from));
    // Everybody's own things only once something is typed.
    if !search.is_empty() {
        for item in &app.document.content.items {
            hits.push(Hit {
                name: item.title.clone(),
                icon: Icon::Check,
                remark: "Item".into(),
                command: Command::Select(item.id),
            });
        }
    }
    let hits = hits.into_iter();
    let mut found: Vec<_> = hits
        .filter_map(|hit| {
            let places = phrase_in(&phrase, &hit.name).or_else(|| matching(&search, &hit.name))?;
            Some((hit, places))
        })
        .collect();
    if !phrase.is_empty() {
        found.sort_by_key(|(hit, _)| !hit.name.to_lowercase().contains(&phrase));
    }
    found
}

pub(crate) fn show(app: &mut App, ctx: &Context, commands: &mut Vec<Command>) {
    let Some(mut finder) = app.finder.take() else {
        return;
    };
    let window = ctx.content_rect();
    let area = Area::new(Id::unique("finder"))
        .kind(egui::UiKind::Modal)
        .sense(Sense::hover())
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 64.0));
    let modal = Modal::new(Id::unique("finder"))
        .area(area)
        .backdrop_color(theme::scrim())
        .frame(theme::floating(0))
        .show(ctx, |ui| {
            ui.set_width((window.width() - 24.0).min(580.0));
            let height = window.height() * 0.7 - 60.0;
            list(ui, app, &mut finder, height, commands);
        });
    if modal.should_close() {
        commands.push(Command::CloseFinder);
    }
    app.finder = Some(finder);
}

fn list(ui: &mut Ui, app: &App, finder: &mut Finder, height: f32, commands: &mut Vec<Command>) {
    // Before the field sees them.
    let (mut step, mut entered) = (0, false);
    ui.input_mut(|input| {
        step += input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown) as isize;
        step -= input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp) as isize;
        entered = input.consume_key(Modifiers::NONE, Key::Enter);
    });
    let edit = TextEdit::singleline(&mut finder.text)
        .id(Id::unique("finder-text"))
        .font(theme::sans(15.0))
        .frame(egui::Frame::new().inner_margin(vec2(16.0, 14.0)))
        .desired_width(f32::INFINITY)
        .hint_text(RichText::new("Search or run a command").color(colors().muted));
    let field = widgets::named(ui.add(edit), "Search");
    if !field.has_focus() {
        field.request_focus();
    }
    let line = Stroke::new(1.0, colors().border);
    ui.painter()
        .hline(field.rect.x_range(), field.rect.bottom(), line);
    if field.changed() {
        finder.selected = 0;
    }
    let mut found = find(app, &finder.text);
    if found.is_empty() {
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.label(RichText::new("Nothing matches. Try fewer letters.").color(colors().muted));
        });
        ui.add_space(14.0);
        return;
    }
    let count = found.len() as isize;
    finder.selected = (finder.selected as isize + step).rem_euclid(count) as usize;
    let mut chosen = entered.then_some(finder.selected);
    egui::Frame::new().inner_margin(6).show(ui, |ui| {
        let mut area = ScrollArea::vertical()
            .id_salt("found")
            .max_height(height.clamp(120.0, 440.0));
        let shown_id = ui.scope_id().with("shown");
        if step != 0 || field.changed() {
            // Keep the selection in view.
            let top = finder.selected as f32 * ROW_HEIGHT;
            let shown = ui.data(|data| data.get_temp::<(f32, f32)>(shown_id));
            let (offset, size) = shown.unwrap_or_default();
            let offset = offset.min(top).max(top + ROW_HEIGHT - size);
            area = area.vertical_scroll_offset(offset.max(0.0));
        }
        let output = area.show_rows(ui, ROW_HEIGHT, found.len(), |ui, range| {
            for index in range {
                let (hit, places) = &found[index];
                let response = row(ui, hit, places, index == finder.selected);
                if response.hovered() && ui.input(|input| input.pointer.is_moving()) {
                    finder.selected = index;
                }
                if response.clicked() {
                    chosen = Some(index);
                }
            }
        });
        let shown = (output.state.clamped_offset().y, output.inner_rect.height());
        ui.data_mut(|data| data.insert_temp(shown_id, shown));
    });
    if let Some(index) = chosen {
        // Closing comes first, so that a command may open something else.
        commands.push(Command::CloseFinder);
        commands.push(found.swap_remove(index).0.command);
    }
}

fn row(ui: &mut Ui, hit: &Hit, places: &[usize], selected: bool) -> Response {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        let name = format!("Go to {}", hit.name);
        WidgetInfo::selected(Role::ListItem, true, selected, name)
    });
    if selected {
        let fill = colors().active;
        ui.painter().rect_filled(rect, theme::ROW_RADIUS, fill);
    }
    let center = rect.center().y;
    let ink = colors().text;
    let at = pos2(rect.left() + 18.0, center);
    icons::paint(ui.painter(), at, 15.0, hit.icon, colors().muted);
    let at = pos2(rect.right() - 10.0, center);
    let font = theme::sans(12.0);
    let align = Align2::RIGHT_CENTER;
    let remark = widgets::line(ui, at, align, &hit.remark, font, colors().muted, 120.0);

    let mut job = LayoutJob::default();
    for (index, letter) in hit.name.char_indices() {
        let format = if places.contains(&index) {
            egui::TextFormat::simple(theme::semibold(theme::BODY), colors().lamp_text)
        } else {
            egui::TextFormat::simple(theme::sans(theme::BODY), ink)
        };
        job.append(letter.encode_utf8(&mut [0; 4]), 0.0, format);
    }
    let left = rect.left() + 36.0;
    let width = (remark.left() - 10.0 - left).max(0.0);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let top = center - galley.size().y / 2.0;
    ui.painter().galley(pos2(left, top), galley, ink);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_match_in_order() {
        assert_eq!(matching("tgsb", "Toggle sidebar"), Some(vec![0, 2, 7, 11]));
        assert_eq!(matching("", "Any"), Some(vec![]));
        assert_eq!(matching("ba", "ab"), None);
        assert_eq!(matching("é", "Café"), Some(vec![3]));
        assert_eq!(phrase_in("to", "What to keep"), Some(vec![5, 6]));
        assert_eq!(phrase_in("tk", "What to keep"), None);
    }

    #[test]
    fn whole_words_come_before_scattered_letters() {
        let app = App::default();
        let names = |text: &str| -> Vec<String> {
            let found = find(&app, text).into_iter();
            found.map(|(hit, _)| hit.name).collect()
        };
        assert_eq!(names("icon")[0], "Draw an icon");
        assert!(names("").contains(&"Toggle sidebar".into()));
        assert!(!names("").contains(&"Draw an icon".into()));
        // Nothing is selected, so there is nothing to delete.
        assert!(!names("delete").contains(&"Delete".into()));
    }
}
