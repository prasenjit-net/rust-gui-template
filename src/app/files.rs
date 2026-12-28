//! Text files. Each is open in a tab of its own, next to the checklist, which
//! is there only once.
use super::{
    App, Command, Dialog, Next, Page,
    notices::{Draft, Severity},
};
use crate::storage::absolute;
use starter_core::FileError;
use starter_editor::{
    Buffer, Editor, Language, Selection,
    text::{SearchOptions, find_matches, replace_matches},
};
use std::{
    ops::Range,
    path::{Path, PathBuf},
};

pub(crate) struct TextFile {
    /// Stays the same while it is open, and is never used again.
    pub(crate) id: u64,
    /// None until it is first saved.
    pub(crate) path: Option<PathBuf>,
    pub(crate) buffer: Buffer,
    pub(crate) editor: Editor,
    pub(crate) find: Option<Find>,
    /// Give the keyboard to the text in the next frame.
    pub(crate) focus: bool,
}

/// The bar above a text, while it is open.
#[derive(Default)]
pub(crate) struct Find {
    pub(crate) text: String,
    pub(crate) with: String,
    pub(crate) options: SearchOptions,
    /// Whether it can also replace.
    pub(crate) replace: bool,
    /// Give the keyboard to its field in the next frame.
    pub(crate) focus: bool,
    /// What was found, and in which revision by what.
    found: Vec<Range<usize>>,
    found_by: Option<(u64, String, SearchOptions)>,
}

impl TextFile {
    fn new(id: u64, path: Option<PathBuf>, text: String) -> Self {
        let mut file = Self {
            id,
            path,
            buffer: Buffer::new(text),
            editor: Editor::default(),
            find: None,
            focus: true,
        };
        file.name_changed();
        file
    }

    pub(crate) fn name(&self) -> String {
        let name = self.path.as_deref().and_then(Path::file_name);
        name.map_or_else(
            || format!("Untitled {}", self.id),
            |name| name.to_string_lossy().into(),
        )
    }

    fn name_changed(&mut self) {
        self.editor.options.name = self.name();
        self.editor.options.language = self
            .path
            .as_deref()
            .map_or(Language::Plain, Language::from_path);
    }

    /// Open the bar, with what is selected already in it.
    fn open_find(&mut self, replace: bool) {
        let selected = self.buffer.selections().primary().range();
        let selected = &self.buffer.text()[selected];
        let find = self.find.get_or_insert_default();
        if !selected.is_empty() && !selected.contains('\n') {
            find.text = selected.to_owned();
        }
        find.replace |= replace;
        find.focus = true;
        self.focus = false;
    }

    /// Every place with what the bar looks for.
    pub(crate) fn found(&mut self) -> &[Range<usize>] {
        let Some(find) = &mut self.find else {
            return &[];
        };
        let revision = self.buffer.revision();
        let known = find.found_by.as_ref();
        let known = known.is_some_and(|(at, text, options)| {
            *at == revision && *text == find.text && *options == find.options
        });
        if !known {
            find.found = find_matches(self.buffer.text(), &find.text, find.options);
            find.found_by = Some((revision, find.text.clone(), find.options));
        }
        &find.found
    }

    /// Which of them is selected.
    pub(crate) fn current(&mut self) -> Option<usize> {
        let selected = self.buffer.selections().primary().range();
        let by_start = |range: &Range<usize>| range.start.cmp(&selected.start);
        let index = self.found().binary_search_by(by_start).ok()?;
        (self.found()[index] == selected).then_some(index)
    }

    /// Select the next one after the caret, or the first one again after the last.
    pub(crate) fn find_next(&mut self) {
        let from = self.buffer.selections().primary().range().end;
        self.select_from(from);
    }

    /// While the text to look for is typed, stay at the same place if it fits.
    pub(crate) fn find_here(&mut self) {
        let from = self.buffer.selections().primary().range().start;
        self.select_from(from);
    }

    fn select_from(&mut self, from: usize) {
        let found = self.found();
        let next = found.iter().find(|range| range.start >= from);
        let next = next.or(found.first()).cloned();
        self.select(next);
    }

    pub(crate) fn find_previous(&mut self) {
        let from = self.buffer.selections().primary().range().start;
        let found = self.found();
        let previous = found.iter().rev().find(|range| range.end <= from);
        let previous = previous.or(found.last()).cloned();
        self.select(previous);
    }

    fn select(&mut self, range: Option<Range<usize>>) {
        // Not possible for a part of a letter, such as one without its accent.
        if let Some(range) = range
            && self
                .buffer
                .set_selections(vec![Selection::from(range.clone())], 0)
                .is_ok()
        {
            self.editor.reveal(range.start);
        }
    }

    /// Replace the selected one and go to the next, or first look for one.
    pub(crate) fn replace(&mut self) {
        if self.current().is_some() {
            let selected = vec![self.buffer.selections().primary()];
            let with = self.find.as_ref().map_or("", |find| &find.with);
            let replaced = self.buffer.replace_ranges(selected, 0, &[with]);
            replaced.expect("what is selected lies between characters");
        }
        self.find_next();
    }

    /// In one step for Undo. Returns how many there were.
    pub(crate) fn replace_all(&mut self) -> usize {
        let found = self.found().to_vec();
        let with = self.find.as_ref().map_or("", |find| &find.with);
        if !found.is_empty() {
            let caret = self.buffer.selections().primary().head;
            let text = replace_matches(self.buffer.text(), &found, with);
            let caret = starter_editor::text::snap_back(&text, caret.min(text.len()));
            self.buffer
                .replace_document(&text)
                .expect("a text begins and ends between characters");
            self.buffer
                .set_selections(vec![Selection::caret(caret)], 0)
                .expect("this was just made to lie between characters");
        }
        found.len()
    }
}

impl App {
    pub(crate) fn file(&self, id: u64) -> Option<&TextFile> {
        self.files.iter().find(|file| file.id == id)
    }

    pub(crate) fn file_mut(&mut self, id: u64) -> Option<&mut TextFile> {
        self.files.iter_mut().find(|file| file.id == id)
    }

    /// The text file in the active tab.
    pub(crate) fn active_file(&self) -> Option<&TextFile> {
        match self.page()? {
            Page::File(id) => self.file(id),
            _ => None,
        }
    }

    pub(super) fn active_file_mut(&mut self) -> Option<&mut TextFile> {
        match self.page()? {
            Page::File(id) => self.file_mut(id),
            _ => None,
        }
    }

    pub(super) fn add_file(&mut self, path: Option<PathBuf>, text: String) {
        self.last_file += 1;
        let file = TextFile::new(self.last_file, path, text);
        self.files.push(file);
        self.show_page(Page::File(self.last_file));
    }

    /// Open a file as what it is: a checklist, or else a text.
    pub(super) fn open(&mut self, path: &Path, now: f64) {
        let path = absolute(path);
        let open = self
            .files
            .iter()
            .find(|file| file.path.as_ref() == Some(&path));
        if let Some(file) = open {
            self.show_page(Page::File(file.id));
            return;
        }
        let json = path.extension();
        if !json.is_some_and(|extension| extension.eq_ignore_ascii_case("json")) {
            self.open_text(&path, now);
            return;
        }
        match starter_core::load(&path) {
            Ok(_) if self.document.dirty() => {
                self.dialog = Some(Dialog::Unsaved(Next::Open(path)));
            }
            Ok(content) => self.show_checklist(path, content, now),
            Err(FileError::Format { source, .. }) => {
                if self.open_text(&path, now) {
                    let name = path.file_name().unwrap_or_default().display();
                    let draft = Draft::new(Severity::Info, format!("Opened {name} as text"));
                    let detail = format!("It is not a checklist: {source}");
                    self.notices.post(draft.detail(detail), now);
                }
            }
            Err(error) => self.report(error.to_string(), now),
        }
    }

    pub(super) fn open_text(&mut self, path: &Path, now: f64) -> bool {
        match starter_core::load_text(path) {
            Ok(text) => {
                self.add_file(Some(path.into()), text);
                self.remember_workspace(now);
                true
            }
            Err(error) => {
                self.report(error.to_string(), now);
                false
            }
        }
    }

    /// Returns whether it is saved now.
    pub(super) fn save_text(&mut self, id: u64, ask_path: bool, now: f64) -> bool {
        let Some(file) = self.file_mut(id) else {
            return false;
        };
        let path = match &file.path {
            Some(path) if !ask_path => path.clone(),
            path => {
                let name = match path {
                    Some(_) => file.name(),
                    None => format!("{}.txt", file.name()),
                };
                let Some(path) = rfd::FileDialog::new().set_file_name(name).save_file() else {
                    return false;
                };
                absolute(&path)
            }
        };
        if let Err(error) = starter_core::save_text(&path, file.buffer.text()) {
            self.report(error.to_string(), now);
            return false;
        }
        file.path = Some(path);
        file.name_changed();
        file.buffer.mark_saved();
        let text = format!("Saved {}", file.name());
        self.remember_workspace(now);
        self.notices.post(Draft::new(Severity::Success, text), now);
        true
    }

    pub(super) fn close_file(&mut self, id: u64, now: f64) {
        if let Some(tab) = self.tabs.iter().position(|page| *page == Page::File(id)) {
            self.remove_tab(tab);
        }
        self.files.retain(|file| file.id != id);
        self.remember_workspace(now);
    }

    /// What the menus do to the text, which gets the keyboard back.
    pub(super) fn edit_text(&mut self, command: &Command) {
        let Some(file) = self.active_file_mut() else {
            return;
        };
        match command {
            Command::Find { replace } => {
                file.open_find(*replace);
                return;
            }
            Command::Undo => file.buffer.undo(),
            _ => file.buffer.redo(),
        };
        let caret = file.buffer.selections().primary().head;
        file.editor.reveal(caret);
        file.focus = true;
    }
}
