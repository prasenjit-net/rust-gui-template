//! The state of the app and everything that changes it. The window shows this
//! state and returns [`Command`]s; menus, shortcuts, buttons and the command
//! palette all use the same ones.
pub(crate) mod files;
pub(crate) mod notices;
pub(crate) mod task;
#[cfg(test)]
mod tests;

use crate::{
    settings::{Appearance, Settings, ThemeChoice},
    storage::{Layout, Storage, Workspace, absolute},
    ui::{self, gallery::Gallery, icons::Icon},
};
use eframe::egui::{Context, Key, KeyboardShortcut, Modifiers, Ui, ViewportCommand};
use files::TextFile;
use notices::{Draft, Notices, Severity};
use starter_core::{Checklist, Item};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use task::{Outcome, Task};

/// What can be open in a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Page {
    Checklist,
    /// A text file, by its id.
    File(u64),
    Controls,
    Lists,
    Editor,
    Feedback,
    Charts,
    Colors,
}

impl Page {
    /// The pages of the component gallery.
    pub(crate) const GALLERY: [Self; 6] = [
        Self::Controls,
        Self::Lists,
        Self::Editor,
        Self::Feedback,
        Self::Charts,
        Self::Colors,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Checklist => "Checklist",
            Self::File(_) => "Text file",
            Self::Controls => "Controls",
            Self::Lists => "Lists and tables",
            Self::Editor => "Text editor",
            Self::Feedback => "Feedback",
            Self::Charts => "Charts",
            Self::Colors => "Colors and type",
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Checklist => Icon::Check,
            Self::File(_) => Icon::File,
            Self::Controls => Icon::Gear,
            Self::Lists => Icon::Rows,
            Self::Editor => Icon::Code,
            Self::Feedback => Icon::Bell,
            Self::Charts => Icon::Chart,
            Self::Colors => Icon::Sun,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SidebarView {
    Items,
    Components,
}

/// The open checklist.
#[derive(Default)]
pub(crate) struct Document {
    /// None until it is first saved.
    pub(crate) path: Option<PathBuf>,
    pub(crate) content: Checklist,
    /// The content as it is in the file.
    saved: Checklist,
}

impl Document {
    fn new(path: Option<PathBuf>, content: Checklist) -> Self {
        Self {
            path,
            saved: content.clone(),
            content,
        }
    }

    pub(crate) fn dirty(&self) -> bool {
        self.content != self.saved
    }

    pub(crate) fn name(&self) -> String {
        let name = self.path.as_deref().and_then(Path::file_name);
        name.map_or("Untitled".into(), |name| name.to_string_lossy().into())
    }
}

/// What the user was about to do when unsaved changes got in the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    New,
    /// Open this checklist in place of the current one.
    Open(PathBuf),
    /// Close a text file.
    Close(u64),
    Quit,
}

pub(crate) enum Dialog {
    Settings,
    About,
    Rename { id: u64, title: String },
    Unsaved(Next),
}

/// The command palette while it is open.
#[derive(Default)]
pub(crate) struct Finder {
    pub(crate) text: String,
    pub(crate) selected: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Command {
    New,
    NewText,
    Open,
    Save,
    SaveAs,
    Quit,
    /// Save everything that is in the way, then go on.
    SaveAnd(Next),
    /// Go on without saving.
    Discard(Next),

    Show(Page),
    Activate(usize),
    CloseTab(usize),
    MoveTab {
        from: usize,
        to: usize,
    },

    AddItem(String),
    Select(u64),
    AskRename(u64),
    Rename(u64, String),
    Delete(u64),
    UndoDelete,

    /// In the active text file.
    Undo,
    Redo,
    Find {
        replace: bool,
    },

    ShowSidebar(SidebarView),
    ToggleSidebar,
    ToggleDetails,
    ToggleLog,
    /// Remember the panes after they were resized.
    KeepLayout,
    SetAppearance(Appearance),
    SwitchTheme,
    SetReopen(bool),

    StartTask,
    CancelTask,
    Post(Box<Draft>),
    ClearNotices,

    OpenFinder,
    CloseFinder,
    AskSettings,
    AskAbout,
    CloseDialog,
}

pub(crate) struct App {
    pub(crate) document: Document,
    /// The item the details are about.
    pub(crate) selected: Option<u64>,
    /// The last deleted item and where it was.
    deleted: Option<(usize, Item)>,
    /// The open text files.
    pub(crate) files: Vec<TextFile>,
    /// The id of the last one that was opened.
    last_file: u64,
    pub(crate) tabs: Vec<Page>,
    pub(crate) active: usize,
    pub(crate) sidebar: SidebarView,
    pub(crate) filter: String,
    pub(crate) layout: Layout,
    /// There is no room for the sidebar next to the details.
    pub(crate) squeezed: bool,
    pub(crate) settings: Settings,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) finder: Option<Finder>,
    pub(crate) notices: Notices,
    pub(crate) task: Option<Task>,
    pub(crate) gallery: Gallery,
    /// None to remember nothing, as in tests.
    storage: Option<Storage>,
    quitting: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            document: Document::new(None, Checklist::sample()),
            selected: None,
            deleted: None,
            files: Vec::new(),
            last_file: 0,
            tabs: vec![Page::Checklist, Page::Controls],
            active: 0,
            sidebar: SidebarView::Components,
            filter: String::new(),
            layout: Layout::default(),
            squeezed: false,
            settings: Settings::default(),
            dialog: None,
            finder: None,
            notices: Notices::default(),
            task: None,
            gallery: Gallery::default(),
            storage: None,
            quitting: false,
        }
    }
}

impl App {
    /// Continue where the last session ended, and open the given file.
    pub(crate) fn restored(storage: Option<Storage>, file: Option<PathBuf>) -> Self {
        let mut app = Self::default();
        if let Some(storage) = &storage {
            let workspace = storage.workspace();
            app.settings = storage.settings();
            app.layout = workspace.layout;
            // The checklist is last, and so in front.
            let files = workspace.texts.into_iter().chain(workspace.file);
            // One that is gone since is not worth an error at every start.
            let reopen = app.settings.reopen;
            for path in files.filter(|path| reopen && path.exists()) {
                app.open(&path, 0.0);
            }
        }
        app.storage = storage;
        if let Some(path) = file {
            app.open(&path, 0.0);
        }
        app
    }

    fn show_checklist(&mut self, path: PathBuf, content: Checklist, now: f64) {
        self.replace_document(Document::new(Some(path), content));
        self.remember_workspace(now);
    }

    fn replace_document(&mut self, document: Document) {
        self.document = document;
        self.selected = None;
        self.deleted = None;
        self.notices.retract("deleted");
        self.show_page(Page::Checklist);
    }

    /// Save what is on this page. Returns whether it is saved now.
    fn save(&mut self, page: Option<Page>, ask_path: bool, now: f64) -> bool {
        match page {
            Some(Page::File(id)) => self.save_text(id, ask_path, now),
            _ => self.save_checklist(ask_path, now),
        }
    }

    fn save_checklist(&mut self, ask_path: bool, now: f64) -> bool {
        let path = match &self.document.path {
            Some(path) if !ask_path => path.clone(),
            _ => {
                let name = self.document.path.as_ref().map_or_else(
                    || format!("{}.json", self.document.content.title.trim()),
                    |_| self.document.name(),
                );
                let dialog = rfd::FileDialog::new().add_filter("Checklist", &["json"]);
                let Some(path) = dialog.set_file_name(name).save_file() else {
                    return false;
                };
                path
            }
        };
        self.save_to(&path, now)
    }

    fn save_to(&mut self, path: &Path, now: f64) -> bool {
        if let Err(error) = starter_core::save(path, &self.document.content) {
            self.report(error.to_string(), now);
            return false;
        }
        self.document.path = Some(absolute(path));
        self.document.saved = self.document.content.clone();
        self.remember_workspace(now);
        let text = format!("Saved {}", self.document.name());
        self.notices.post(Draft::new(Severity::Success, text), now);
        true
    }

    /// The pages with changes that this would lose.
    pub(crate) fn at_risk(&self, next: &Next) -> Vec<Page> {
        let mut pages = match next {
            Next::New | Next::Open(_) => vec![Page::Checklist],
            Next::Close(id) => vec![Page::File(*id)],
            Next::Quit => {
                let files = self.files.iter().map(|file| Page::File(file.id));
                std::iter::once(Page::Checklist).chain(files).collect()
            }
        };
        pages.retain(|page| self.dirty(*page));
        pages
    }

    /// Whether there is something to save on this page.
    pub(crate) fn dirty(&self, page: Page) -> bool {
        match page {
            Page::Checklist => self.document.dirty(),
            Page::File(id) => self.file(id).is_some_and(|file| file.buffer.is_dirty()),
            _ => false,
        }
    }

    /// What the tab of this page says.
    pub(crate) fn name(&self, page: Page) -> String {
        match page {
            Page::Checklist => self.document.name(),
            Page::File(id) => self.file(id).map(TextFile::name).unwrap_or_default(),
            _ => page.name().into(),
        }
    }

    /// Do it now, or ask first if changes would be lost.
    fn go_on(&mut self, next: Next, ctx: &Context) {
        if self.at_risk(&next).is_empty() {
            self.finish(next, ctx);
        } else {
            self.dialog = Some(Dialog::Unsaved(next));
        }
    }

    fn finish(&mut self, next: Next, ctx: &Context) {
        self.dialog = None;
        match next {
            Next::New => self.replace_document(Document::new(None, Checklist::new("Untitled"))),
            Next::Open(path) => match starter_core::load(&path) {
                Ok(content) => self.show_checklist(path, content, now(ctx)),
                Err(error) => self.report(error.to_string(), now(ctx)),
            },
            Next::Close(id) => self.close_file(id, now(ctx)),
            Next::Quit => {
                self.quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    /// An error stays on screen until it is dismissed.
    fn report(&mut self, error: String, now: f64) {
        self.notices.post(Draft::new(Severity::Error, error), now);
    }

    fn remember_workspace(&mut self, now: f64) {
        let workspace = Workspace {
            file: self.document.path.clone(),
            texts: self
                .files
                .iter()
                .filter_map(|file| file.path.clone())
                .collect(),
            layout: self.layout,
        };
        let storage = self.storage.as_ref();
        if let Some(Err(error)) = storage.map(|storage| storage.save_workspace(&workspace)) {
            self.report(error, now);
        }
    }

    fn remember_settings(&mut self, now: f64) {
        let storage = self.storage.as_ref();
        if let Some(Err(error)) = storage.map(|storage| storage.save_settings(&self.settings)) {
            self.report(error, now);
        }
    }

    pub(crate) fn page(&self) -> Option<Page> {
        self.tabs.get(self.active).copied()
    }

    fn show_page(&mut self, page: Page) {
        let open = self.tabs.iter().position(|open| *open == page);
        self.active = open.unwrap_or_else(|| {
            self.tabs.push(page);
            self.tabs.len() - 1
        });
        self.focus_text();
    }

    /// A text that comes to the front can be typed in at once.
    fn focus_text(&mut self) {
        if let Some(file) = self.active_file_mut() {
            file.focus = true;
        }
    }

    /// Closing the tab of a text file closes the file.
    fn close_tab(&mut self, index: usize, ctx: &Context) {
        match self.tabs.get(index) {
            Some(Page::File(id)) => self.go_on(Next::Close(*id), ctx),
            _ => self.remove_tab(index),
        }
    }

    fn remove_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.tabs.remove(index);
            if index < self.active || self.active >= self.tabs.len() {
                self.active = self.active.saturating_sub(1);
            }
            self.focus_text();
        }
    }

    fn move_tab(&mut self, from: usize, to: usize) {
        if from < self.tabs.len() && to < self.tabs.len() {
            let active = self.page();
            let page = self.tabs.remove(from);
            self.tabs.insert(to, page);
            self.active = self
                .tabs
                .iter()
                .position(|open| Some(*open) == active)
                .unwrap_or(0);
        }
    }

    fn show_sidebar(&mut self, show: bool) {
        self.layout.sidebar = show;
        if show && self.squeezed {
            self.layout.details = false;
        }
    }

    pub(crate) fn sidebar_shown(&self) -> bool {
        self.layout.sidebar && !self.squeezed
    }

    pub(crate) fn apply(&mut self, command: Command, ctx: &Context) {
        let now = now(ctx);
        match command {
            Command::New => self.go_on(Next::New, ctx),
            Command::NewText => self.add_file(None, String::new()),
            Command::Open => {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.open(&path, now);
                }
            }
            Command::Quit => self.go_on(Next::Quit, ctx),
            Command::Save => {
                self.save(self.page(), false, now);
            }
            Command::SaveAs => {
                self.save(self.page(), true, now);
            }
            Command::SaveAnd(next) => {
                let pages = self.at_risk(&next);
                let mut pages = pages.into_iter();
                if pages.all(|page| self.save(Some(page), false, now)) {
                    self.finish(next, ctx);
                }
            }
            Command::Discard(next) => self.finish(next, ctx),

            Command::Show(page) => self.show_page(page),
            Command::Activate(index) => {
                self.active = index.min(self.tabs.len().saturating_sub(1));
                self.focus_text();
            }
            Command::CloseTab(index) => self.close_tab(index, ctx),
            Command::MoveTab { from, to } => self.move_tab(from, to),

            Command::AddItem(title) => {
                self.selected = Some(self.document.content.add(title.trim()));
            }
            Command::Select(id) => {
                self.selected = Some(id);
                self.show_page(Page::Checklist);
            }
            Command::AskRename(id) => {
                if let Some(item) = self.document.content.item(id) {
                    let title = item.title.clone();
                    self.dialog = Some(Dialog::Rename { id, title });
                }
            }
            Command::Rename(id, title) => {
                self.dialog = None;
                if let Some(item) = self.document.content.item_mut(id) {
                    item.title = title;
                }
            }
            Command::Delete(id) => {
                // Undo is kinder than a question before every deletion.
                if let Some((index, item)) = self.document.content.remove(id) {
                    let text = format!("Deleted \u{201c}{}\u{201d}", item.title);
                    let draft = Draft::new(Severity::Info, text)
                        .action("Undo", Command::UndoDelete)
                        .key("deleted");
                    self.notices.post(draft, now);
                    self.deleted = Some((index, item));
                    self.selected = self.selected.filter(|selected| *selected != id);
                }
            }
            Command::UndoDelete => {
                if let Some((index, item)) = self.deleted.take() {
                    self.document.content.insert(index, item);
                    self.notices.retract("deleted");
                }
            }

            Command::Undo | Command::Redo | Command::Find { .. } => self.edit_text(&command),

            Command::ShowSidebar(view) => {
                self.sidebar = view;
                self.show_sidebar(true);
                self.remember_workspace(now);
            }
            Command::ToggleSidebar => {
                self.show_sidebar(!self.sidebar_shown());
                self.remember_workspace(now);
            }
            Command::ToggleDetails => {
                self.layout.details = !self.layout.details;
                self.remember_workspace(now);
            }
            Command::ToggleLog => {
                self.layout.log = !self.layout.log;
                self.remember_workspace(now);
            }
            Command::KeepLayout => self.remember_workspace(now),
            Command::SetAppearance(appearance) => {
                self.settings.appearance = appearance;
                self.remember_settings(now);
            }
            Command::SwitchTheme => {
                self.settings.appearance.theme = match ui::theme::current() {
                    ui::theme::Theme::Day => ThemeChoice::Dark,
                    _ => ThemeChoice::Light,
                };
                self.remember_settings(now);
            }
            Command::SetReopen(reopen) => {
                self.settings.reopen = reopen;
                self.remember_settings(now);
            }

            Command::StartTask => {
                if self.task.is_none() {
                    self.task = Some(Task::start("Counting to a hundred", ctx, example_work));
                }
            }
            Command::CancelTask => {
                if let Some(task) = &self.task {
                    task.cancel();
                }
            }
            Command::Post(draft) => self.notices.post(*draft, now),
            Command::ClearNotices => self.notices.clear(),

            Command::OpenFinder => self.finder = Some(Finder::default()),
            Command::CloseFinder => {
                self.finder = None;
                self.focus_text();
            }
            Command::AskSettings => self.dialog = Some(Dialog::Settings),
            Command::AskAbout => self.dialog = Some(Dialog::About),
            Command::CloseDialog => {
                self.dialog = None;
                self.focus_text();
            }
        }
    }

    /// Take in what the background has done since the last frame.
    fn receive(&mut self, now: f64) {
        let Some(outcome) = self.task.as_mut().and_then(Task::poll) else {
            return;
        };
        self.task = None;
        let draft = match outcome {
            Outcome::Done(text) => Draft::new(Severity::Success, text),
            Outcome::Cancelled => Draft::new(Severity::Info, "Cancelled"),
            Outcome::Failed(text) => Draft::new(Severity::Error, "The task failed").detail(text),
        };
        self.notices.post(draft, now);
    }

    /// One frame: news first, then shortcuts, then the window.
    pub(crate) fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.receive(now(&ctx));
        let closing = ctx.input(|input| input.viewport().close_requested());
        if closing && !self.quitting && !self.at_risk(&Next::Quit).is_empty() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.go_on(Next::Quit, &ctx);
        }
        let mut commands = Vec::new();
        if self.dialog.is_none() && self.finder.is_none() {
            commands.extend(self.shortcut(ui));
        }
        ui::workbench(self, ui, &mut commands);
        if !commands.is_empty() {
            for command in commands {
                self.apply(command, &ctx);
            }
            ctx.request_repaint();
        }
        if let Some(seconds) = self.notices.next_change(now(&ctx)) {
            ctx.request_repaint_after(Duration::from_secs_f64(seconds));
        }
    }

    /// The menus show these keys; `ui/title.rs` names them.
    fn shortcut(&self, ui: &mut Ui) -> Option<Command> {
        let command = Modifiers::COMMAND;
        let text = self.active_file().is_some();
        // Longer combinations first: the shorter one would match them too.
        let shortcuts = [
            (command | Modifiers::SHIFT, Key::N, Command::NewText),
            (command | Modifiers::SHIFT, Key::S, Command::SaveAs),
            (command, Key::S, Command::Save),
            (command, Key::N, Command::New),
            (command, Key::O, Command::Open),
            (command, Key::W, Command::CloseTab(self.active)),
            (command, Key::K, Command::OpenFinder),
            (command, Key::P, Command::OpenFinder),
            (command, Key::B, Command::ToggleSidebar),
            (command, Key::I, Command::ToggleDetails),
            (command, Key::J, Command::ToggleLog),
            (command, Key::Comma, Command::AskSettings),
            (command, Key::Q, Command::Quit),
        ];
        // The editor itself knows those for Undo and Redo.
        let find = [
            (command, Key::F, Command::Find { replace: false }),
            (command, Key::R, Command::Find { replace: true }),
        ];
        let find = find.into_iter().filter(|_| text);
        shortcuts
            .into_iter()
            .chain(find)
            .find_map(|(modifiers, key, command)| {
                let shortcut = KeyboardShortcut::new(modifiers, key);
                ui.input_mut(|input| input.consume_shortcut(&shortcut))
                    .then_some(command)
            })
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        crate::platform::window_buttons::center(frame, f64::from(ui::TITLE_HEIGHT));
        #[cfg(not(target_os = "macos"))]
        let _ = frame;
        self.show(ui);
    }
}

fn now(ctx: &Context) -> f64 {
    ctx.input(|input| input.time)
}

/// Stands for something slow. Real work reports in the same way.
fn example_work(report: &task::Reporter) -> Result<String, String> {
    for step in 1..=100_u8 {
        std::thread::sleep(Duration::from_millis(30));
        if !report.progress(f32::from(step) / 100.0) {
            break;
        }
    }
    Ok("Counted to a hundred".into())
}
