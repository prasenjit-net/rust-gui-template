//! The whole window, driven through what screen readers see: a test clicks and
//! types like a user does. Set `APP_SCREENSHOTS` to a folder to also save
//! pictures of it there (`make screenshots`).
use super::*;
use eframe::egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};

use std::fs;

mod text_files;

type Window = Harness<'static, App>;

fn window(app: App) -> Window {
    sized_window(app, [1180.0, 740.0])
}

fn sized_window(app: App, size: [f32; 2]) -> Window {
    let sharp = std::env::var_os("APP_SCREENSHOTS").is_some();
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(if sharp { 2.0 } else { 1.0 })
        .with_context_setup(|ctx| {
            crate::platform::configure_fonts(ctx);
            ui::theme::configure(ctx);
        })
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run_steps(3);
    harness
}

fn screenshot(harness: &mut Window, name: &str) {
    if let Some(folder) = std::env::var_os("APP_SCREENSHOTS") {
        let path = Path::new(&folder).join(name).with_extension("png");
        harness.render().unwrap().save(path).unwrap();
    }
}

fn click(harness: &mut Window, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(3);
}

fn press(harness: &mut Window, key: Key) {
    harness.key_press(key);
    harness.run_steps(3);
}

fn command(harness: &mut Window, key: Key) {
    harness.key_press_modifiers(Modifiers::COMMAND, key);
    harness.run_steps(3);
}

fn type_into(harness: &mut Window, label: &str, text: &str) {
    let field = harness.get_by_role_and_label(Role::TextInput, label);
    field.focus();
    harness.run_steps(2);
    let field = harness.get_by_role_and_label(Role::TextInput, label);
    field.type_text(text);
    harness.run_steps(3);
}

fn themed(theme: ThemeChoice) -> App {
    let mut app = App::default();
    app.settings.appearance.theme = theme;
    app
}

/// An app whose document is a file in the folder.
fn with_file(folder: &Path) -> App {
    let path = folder.join("list.json");
    starter_core::save(&path, &Checklist::sample()).unwrap();
    App::restored(None, Some(path))
}

#[test]
fn every_page_fits_in_every_theme_and_size() {
    let themes = [
        ThemeChoice::Dark,
        ThemeChoice::Light,
        ThemeChoice::HighContrast,
    ];
    for theme in themes {
        for size in [[680.0, 460.0], [900.0, 600.0], [1600.0, 1000.0]] {
            let mut app = themed(theme);
            app.settings.appearance.roomy = size[0] > 1000.0;
            app.layout.details = true;
            app.layout.log = size[1] > 500.0;
            app.selected = Some(app.document.content.items[1].id);
            app.add_file(None, "let long = \"line\"; ".repeat(40));
            app.edit_text(&Command::Find { replace: true });
            app.tabs = vec![Page::Checklist, Page::File(1)];
            app.tabs.extend(Page::GALLERY);
            let count = app.tabs.len();
            let mut harness = sized_window(app, size);
            for index in 0..count {
                harness.state_mut().active = index;
                harness.run_steps(3);
                let state = harness.state();
                assert_eq!(state.squeezed, size[0] < 910.0, "{size:?}");
            }
        }
    }
}

#[test]
fn items_are_added_ticked_and_edited() {
    let mut harness = window(App::default());
    let before = harness.state().document.content.progress();
    type_into(&mut harness, "Add an item", "Order the cake");
    press(&mut harness, Key::Enter);
    let content = &harness.state().document.content;
    assert_eq!(content.progress().total, before.total + 1);
    assert_eq!(content.items.last().unwrap().title, "Order the cake");
    // Ready for the next one, without a click.
    let field = harness.get_by_role_and_label(Role::TextInput, "Add an item");
    assert!(field.is_focused());

    click(&mut harness, "Done: Order the cake");
    let progress = harness.state().document.content.progress();
    assert_eq!(progress.done, before.done + 1);

    command(&mut harness, Key::I);
    type_into(&mut harness, "Title", " and candles");
    let state = harness.state();
    let item = state
        .document
        .content
        .item(state.selected.unwrap())
        .unwrap();
    assert!(item.title.contains("and candles"), "{}", item.title);
}

#[test]
fn a_deleted_item_can_be_brought_back() {
    let mut harness = window(App::default());
    let content = harness.state().document.content.clone();
    let id = content.items[1].id;
    harness.state_mut().selected = Some(id);
    command(&mut harness, Key::I);
    click(&mut harness, "Delete");
    assert!(harness.state().document.content.item(id).is_none());
    assert!(harness.state().selected.is_none());
    click(&mut harness, "Undo");
    assert_eq!(harness.state().document.content, content);
    // The offer is gone with it.
    assert!(harness.query_by_label("Undo").is_none());
}

#[test]
fn the_palette_finds_and_runs_commands() {
    let mut harness = window(App::default());
    command(&mut harness, Key::K);
    assert!(harness.state().finder.is_some());
    type_into(&mut harness, "Search", "toggle log");
    press(&mut harness, Key::Enter);
    assert!(harness.state().finder.is_none());
    assert!(harness.state().layout.log);

    // It opens a page too, and one command may lead to a dialog.
    command(&mut harness, Key::K);
    type_into(&mut harness, "Search", "charts");
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().page(), Some(Page::Charts));
    command(&mut harness, Key::K);
    type_into(&mut harness, "Search", "about");
    press(&mut harness, Key::Enter);
    assert!(matches!(harness.state().dialog, Some(Dialog::About)));
    press(&mut harness, Key::Escape);
    assert!(harness.state().dialog.is_none());
}

#[test]
fn menus_do_what_they_say() {
    let mut harness = window(App::default());
    click(&mut harness, "View");
    click(&mut harness, "Toggle details");
    assert!(harness.state().layout.details);
}

#[test]
fn unsaved_changes_are_not_lost_by_accident() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = window(with_file(folder.path()));
    assert!(!harness.state().document.dirty());
    let changed = |harness: &mut Window| {
        let id = harness.state().document.content.items[0].id;
        let rename = Command::Rename(id, "Changed".into());
        let ctx = harness.ctx.clone();
        harness.state_mut().apply(rename, &ctx);
        harness.run_steps(3);
    };
    changed(&mut harness);
    command(&mut harness, Key::N);
    assert!(matches!(
        harness.state().dialog,
        Some(Dialog::Unsaved(Next::New))
    ));
    press(&mut harness, Key::Escape);
    assert!(harness.state().document.dirty());

    // Save, then go on.
    command(&mut harness, Key::N);
    let dialog = harness.get_all_by_label("Save").last().unwrap();
    dialog.click();
    harness.run_steps(3);
    let state = harness.state();
    assert!(state.document.path.is_none() && state.document.content.items.is_empty());
    let saved = fs::read_to_string(folder.path().join("list.json")).unwrap();
    assert!(saved.contains("Changed"));

    // Or go on without saving.
    let path = folder.path().join("list.json");
    let mut harness = window(App::restored(None, Some(path)));
    let id = harness.state().document.content.items[0].id;
    let ctx = harness.ctx.clone();
    harness.state_mut().apply(Command::Delete(id), &ctx);
    harness.run_steps(3);
    command(&mut harness, Key::N);
    click(&mut harness, "Don’t save");
    assert!(harness.state().document.content.items.is_empty());
    let kept = fs::read_to_string(folder.path().join("list.json")).unwrap();
    assert_eq!(kept, saved);
}

#[test]
fn a_file_is_saved_and_reopened_next_time() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("data");
    let path = folder.path().join("list.json");
    let storage = || Some(Storage::new(data.clone()));
    starter_core::save(&path, &Checklist::sample()).unwrap();
    let mut harness = window(App::restored(storage(), Some(path.clone())));
    type_into(&mut harness, "Add an item", "Remember me");
    press(&mut harness, Key::Enter);
    command(&mut harness, Key::S);
    assert!(!harness.state().document.dirty());
    command(&mut harness, Key::J);

    let app = App::restored(storage(), None);
    assert_eq!(app.document.path.as_deref(), Some(&*path));
    assert_eq!(
        app.document.content.items.last().unwrap().title,
        "Remember me"
    );
    assert!(app.layout.log);

    // Unless told not to, or when the file is gone.
    let mut harness = window(app);
    let ctx = harness.ctx.clone();
    harness.state_mut().apply(Command::SetReopen(false), &ctx);
    assert!(App::restored(storage(), None).document.path.is_none());
    harness.state_mut().apply(Command::SetReopen(true), &ctx);
    fs::remove_file(&path).unwrap();
    let app = App::restored(storage(), None);
    assert!(app.document.path.is_none() && app.notices.history().is_empty());
}

#[test]
fn a_file_that_cannot_be_read_is_reported() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("broken.json");
    fs::write(&path, "{").unwrap();
    let harness = window(App::restored(None, Some(path.clone())));
    let state = harness.state();
    assert!(state.document.path.is_none());
    // It can still be mended by hand.
    assert_eq!(state.active_file().unwrap().buffer.text(), "{");
    assert_eq!(
        state.notices.history()[0].text,
        "Opened broken.json as text"
    );

    fs::write(&path, [0xff, 0xfe]).unwrap();
    let harness = window(App::restored(None, Some(path)));
    let notice = &harness.state().notices.history()[0];
    assert_eq!(notice.severity, Severity::Error);
    assert!(notice.text.contains("broken.json"), "{}", notice.text);
    assert!(harness.state().files.is_empty());
}

#[test]
fn tabs_close_and_move() {
    let mut app = App {
        tabs: vec![Page::Checklist, Page::Controls, Page::Charts],
        active: 1,
        ..App::default()
    };
    app.move_tab(1, 2);
    assert_eq!(app.page(), Some(Page::Controls));
    app.remove_tab(0);
    assert_eq!(app.tabs, [Page::Charts, Page::Controls]);
    assert_eq!(app.page(), Some(Page::Controls));
    let mut harness = window(app);
    click(&mut harness, "Close Controls");
    command(&mut harness, Key::W);
    assert!(harness.state().page().is_none());
    // The empty window offers a way on.
    click(&mut harness, "Open the checklist");
    assert_eq!(harness.state().page(), Some(Page::Checklist));
}

#[test]
fn settings_take_effect_at_once() {
    let mut harness = window(themed(ThemeChoice::Dark));
    command(&mut harness, Key::Comma);
    click(&mut harness, "Roomy");
    assert!(harness.state().settings.appearance.roomy);
    press(&mut harness, Key::Escape);
    assert!(harness.state().dialog.is_none());
    click(&mut harness, "Switch theme");
    let theme = harness.state().settings.appearance.theme;
    assert_eq!(theme, ThemeChoice::Light);
}

#[test]
fn a_task_can_be_cancelled() {
    let mut harness = window(App::default());
    harness.state_mut().show_page(Page::Feedback);
    harness.run_steps(3);
    click(&mut harness, "Start a task");
    assert!(harness.state().task.is_some());
    click(&mut harness, "Cancel");
    let started = std::time::Instant::now();
    while harness.state().task.is_some() {
        assert!(started.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
        harness.step();
    }
    assert_eq!(harness.state().notices.history()[0].text, "Cancelled");
}

fn screenshots_wanted() -> bool {
    std::env::var_os("APP_SCREENSHOTS").is_some()
}

/// The example document, saved, with its second item open.
fn example(theme: ThemeChoice) -> App {
    let mut app = themed(theme);
    app.document.saved = app.document.content.clone();
    app.sidebar = SidebarView::Items;
    app.layout.details = true;
    app.selected = Some(app.document.content.items[1].id);
    app
}

/// Pictures for the README, and to look at after a change to the theme.
#[test]
fn screenshots_of_themes() {
    if !screenshots_wanted() {
        return;
    }
    let mut harness = window(example(ThemeChoice::Dark));
    let first = harness.state().document.content.items[0].id;
    let ctx = harness.ctx.clone();
    harness.state_mut().apply(Command::Delete(first), &ctx);
    harness.run_steps(20);
    screenshot(&mut harness, "checklist-dark");
    let mut harness = window(example(ThemeChoice::Light));
    screenshot(&mut harness, "checklist-light");
    let mut harness = window(example(ThemeChoice::HighContrast));
    screenshot(&mut harness, "checklist-contrast");
}

#[test]
fn screenshots_of_dialogs() {
    if !screenshots_wanted() {
        return;
    }
    let mut harness = window(example(ThemeChoice::Dark));
    command(&mut harness, Key::K);
    type_into(&mut harness, "Search", "to");
    screenshot(&mut harness, "palette");
    press(&mut harness, Key::Escape);
    command(&mut harness, Key::Comma);
    screenshot(&mut harness, "settings");
    let mut harness = sized_window(example(ThemeChoice::Dark), [680.0, 460.0]);
    screenshot(&mut harness, "small");
}

fn gallery_screenshots(theme: ThemeChoice) {
    if !screenshots_wanted() {
        return;
    }
    for page in Page::GALLERY {
        let mut app = themed(theme);
        app.show_page(page);
        app.layout.log = page == Page::Feedback;
        let mut harness = window(app);
        if page == Page::Feedback {
            click(&mut harness, "Offer an action");
            click(&mut harness, "Error");
            harness.run_steps(20);
        }
        screenshot(&mut harness, &format!("{page:?}-{theme:?}").to_lowercase());
    }
}

#[test]
fn screenshots_of_the_dark_gallery() {
    gallery_screenshots(ThemeChoice::Dark);
}

#[test]
fn screenshots_of_the_light_gallery() {
    gallery_screenshots(ThemeChoice::Light);
}
