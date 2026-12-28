//! Text files in the window: opened, edited, searched and saved like by a user.
use super::*;
use starter_editor::Language;

/// A window with this file open, and the keyboard in its text.
fn with_text(folder: &Path, name: &str, text: &str) -> Window {
    let path = folder.join(name);
    fs::write(&path, text).unwrap();
    window(App::restored(None, Some(path)))
}

fn text(harness: &Window) -> String {
    let file = harness.state().active_file().unwrap();
    file.buffer.text().to_owned()
}

fn selected(harness: &Window) -> std::ops::Range<usize> {
    let file = harness.state().active_file().unwrap();
    file.buffer.selections().primary().range()
}

fn type_text(harness: &mut Window, text: &str) {
    harness.event(eframe::egui::Event::Text(text.into()));
    harness.run_steps(3);
}

fn context_menu(harness: &mut Window, name: &str) {
    harness
        .get_by_role_and_label(Role::MultilineTextInput, name)
        .click_secondary();
    harness.run_steps(3);
}

#[test]
fn the_context_menu_is_narrow_and_acts_on_the_text() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = with_text(folder.path(), "notes.txt", "one");
    type_text(&mut harness, "x");
    context_menu(&mut harness, "notes.txt");
    let entry = harness.get_by_role_and_label(Role::MenuItem, "Undo");
    assert!(entry.rect().width() < 260.0, "{:?}", entry.rect());
    entry.click();
    harness.run_steps(3);
    assert_eq!(text(&harness), "one");
    type_text(&mut harness, "y");
    assert_eq!(text(&harness), "yone");
}

#[test]
fn a_text_is_edited_and_saved() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = with_text(folder.path(), "notes.rs", "one\r\ntwo\r\n");
    let state = harness.state();
    assert_eq!(state.name(state.page().unwrap()), "notes.rs");
    let language = state.active_file().unwrap().editor.options.language;
    assert_eq!(language, Language::Rust);
    // The checklist is untouched next to it.
    assert_eq!(state.tabs[0], Page::Checklist);
    harness.get_by_label("Line 1, column 1");

    type_text(&mut harness, "zero ");
    harness.get_by_label("Line 1, column 6");
    assert!(harness.state().dirty(Page::File(1)));
    command(&mut harness, Key::S);
    assert!(!harness.state().dirty(Page::File(1)));
    let saved = fs::read_to_string(folder.path().join("notes.rs")).unwrap();
    assert_eq!(saved, "zero one\r\ntwo\r\n");

    // From the menu, and then on with typing.
    click(&mut harness, "Edit");
    click(&mut harness, "Undo");
    assert_eq!(text(&harness), "one\r\ntwo\r\n");
    type_text(&mut harness, "1 ");
    assert_eq!(text(&harness), "1 one\r\ntwo\r\n");
}

#[test]
fn closing_and_quitting_ask_about_changed_texts() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = with_text(folder.path(), "notes.txt", "one");
    let path = folder.path().join("notes.txt");
    type_text(&mut harness, "x");
    command(&mut harness, Key::W);
    assert!(matches!(
        harness.state().dialog,
        Some(Dialog::Unsaved(Next::Close(1)))
    ));
    // The dialog has the keyboard, not the text behind it.
    type_text(&mut harness, "y");
    assert_eq!(text(&harness), "xone");
    press(&mut harness, Key::Escape);
    type_text(&mut harness, "y");
    assert_eq!(text(&harness), "xyone");

    // Both are named, and saved together.
    let list = folder.path().join("list.json");
    let content = Checklist::sample();
    let ctx = harness.ctx.clone();
    let state = harness.state_mut();
    state.document = Document::new(Some(list.clone()), content);
    state.apply(Command::AddItem("New".into()), &ctx);
    state.apply(Command::Quit, &ctx);
    harness.run_steps(3);
    let question = "These files have changes that are lost by quitting without \
                    saving: list.json, notes.txt.";
    harness.get_by_label(question);
    click(&mut harness, "Save all");
    assert!(harness.state().quitting);
    assert_eq!(fs::read_to_string(&path).unwrap(), "xyone");
    assert!(fs::read_to_string(&list).unwrap().contains("New"));

    harness.state_mut().focus_text();
    harness.run_steps(3);
    type_text(&mut harness, "z");
    command(&mut harness, Key::W);
    click(&mut harness, "Don’t save");
    assert!(harness.state().files.is_empty());
    assert_eq!(harness.state().page(), Some(Page::Controls));
    assert_eq!(fs::read_to_string(&path).unwrap(), "xyone");
}

#[test]
fn a_new_text_gets_its_own_tab() {
    let mut harness = window(App::default());
    for _ in 0..2 {
        harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::N);
        harness.run_steps(3);
    }
    type_text(&mut harness, "second");
    assert_eq!(text(&harness), "second");
    click(&mut harness, "Untitled 1 tab");
    type_text(&mut harness, "first");
    assert_eq!(text(&harness), "first");
    // Nothing is lost by closing an empty one.
    let ctx = harness.ctx.clone();
    harness.state_mut().apply(Command::NewText, &ctx);
    harness.run_steps(3);
    command(&mut harness, Key::W);
    assert!(harness.state().dialog.is_none());
    assert_eq!(harness.state().files.len(), 2);
}

#[test]
fn text_is_found_and_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = with_text(folder.path(), "notes.txt", "Tea, tea and teapots");
    command(&mut harness, Key::F);
    type_text(&mut harness, "tea");
    assert_eq!(text(&harness), "Tea, tea and teapots");
    harness.get_by_label("1 of 3");
    press(&mut harness, Key::Enter);
    assert_eq!(selected(&harness), 5..8);
    click(&mut harness, "Whole word");
    harness.get_by_label("2 of 2");
    press(&mut harness, Key::Enter);
    click(&mut harness, "Whole word");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    harness.run_steps(3);

    command(&mut harness, Key::R);
    type_into(&mut harness, "Replace with", "coffee");
    click(&mut harness, "Replace all");
    assert_eq!(text(&harness), "coffee, coffee and coffeepots");
    harness.get_by_label("No results");
    press(&mut harness, Key::Escape);
    let file = harness.state().active_file().unwrap();
    assert!(file.find.is_some(), "the keyboard is on a button");
    click(&mut harness, "Close search");
    // One step, and the text has the keyboard again.
    command(&mut harness, Key::Z);
    assert_eq!(text(&harness), "Tea, tea and teapots");
}

#[test]
fn replacing_goes_on_to_the_next() {
    let mut app = App::default();
    app.add_file(None, "a b a b a".into());
    app.edit_text(&Command::Find { replace: true });
    let file = app.active_file_mut().unwrap();
    let find = file.find.as_mut().unwrap();
    (find.text, find.with) = ("a".into(), "aa".into());
    file.find_here();
    assert_eq!(file.current(), Some(0));
    file.replace();
    assert_eq!(file.buffer.text(), "aa b a b a");
    // The new text is not searched again on the way.
    assert_eq!(file.buffer.selections().primary().range(), 5..6);
    file.find_previous();
    assert_eq!(file.buffer.selections().primary().range(), 1..2);
    file.find_previous();
    file.find_previous();
    assert_eq!(file.buffer.selections().primary().range(), 9..10);
}

#[test]
fn escape_closes_the_search_and_goes_back_to_the_text() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = with_text(folder.path(), "notes.txt", "one two");
    for _ in 0..2 {
        command(&mut harness, Key::F);
        type_text(&mut harness, "two");
        press(&mut harness, Key::Escape);
        assert!(harness.state().active_file().unwrap().find.is_none());
        assert_eq!(selected(&harness), 4..7);
    }
    type_text(&mut harness, "2");
    assert_eq!(text(&harness), "one 2");
}

#[test]
fn texts_are_open_again_next_time() {
    let folder = tempfile::tempdir().unwrap();
    let storage = || Some(Storage::new(folder.path().join("data")));
    let paths = ["a.md", "b.py", "c.txt"].map(|name| folder.path().join(name));
    let mut app = App::restored(storage(), None);
    for path in &paths {
        fs::write(path, "text").unwrap();
        app.open(path, 0.0);
    }
    // Opening it once more only shows it.
    app.open(&paths[0], 0.0);
    assert_eq!((app.files.len(), app.page()), (3, Some(Page::File(1))));
    app.close_file(2, 0.0);
    fs::remove_file(&paths[2]).unwrap();
    let app = App::restored(storage(), None);
    assert_eq!(app.files.len(), 1);
    assert_eq!(app.files[0].path.as_deref(), Some(&*paths[0]));
    assert!(app.notices.history().is_empty());
}

#[test]
fn another_checklist_does_not_replace_a_changed_one_unasked() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("list.json");
    starter_core::save(&path, &Checklist::new("Other")).unwrap();
    let mut harness = window(App::default());
    let ctx = harness.ctx.clone();
    harness.state_mut().document.content.add("Mine");
    harness.state_mut().open(&path, 0.0);
    harness.run_steps(3);
    assert_ne!(harness.state().document.content.title, "Other");
    let next = Next::Open(path.clone());
    assert!(matches!(&harness.state().dialog, Some(Dialog::Unsaved(open)) if *open == next));
    harness.state_mut().apply(Command::Discard(next), &ctx);
    assert_eq!(harness.state().document.content.title, "Other");
}

#[test]
fn the_text_size_is_a_setting() {
    let mut harness = window(App::default());
    let ctx = harness.ctx.clone();
    harness.state_mut().apply(Command::NewText, &ctx);
    command(&mut harness, Key::Comma);
    click(&mut harness, "Large");
    press(&mut harness, Key::Escape);
    let options = &harness.state().active_file().unwrap().editor.options;
    assert_eq!(options.font.size, 16.0);
}

fn screenshots(theme: ThemeChoice, name: &str) {
    if !screenshots_wanted() {
        return;
    }
    let mut app = example(theme);
    app.layout.details = false;
    let code = include_str!("../../ui/log.rs").to_owned();
    app.add_file(Some("log.rs".into()), code);
    app.edit_text(&Command::Find { replace: true });
    let file = app.active_file_mut().unwrap();
    file.find.as_mut().unwrap().text = "notice".into();
    file.find_here();
    file.find_next();
    let mut harness = window(app);
    harness.run_steps(20);
    screenshot(&mut harness, name);
}

/// The smallest window, with everything above the text open.
#[test]
fn screenshots_of_the_small_editor() {
    if !screenshots_wanted() {
        return;
    }
    let mut app = example(ThemeChoice::Dark);
    let text = include_str!("../../../samples/release-notes.md").to_owned();
    app.add_file(Some("release-notes.md".into()), text);
    app.edit_text(&Command::Find { replace: true });
    let mut harness = sized_window(app, [680.0, 460.0]);
    screenshot(&mut harness, "text-small");
    click(&mut harness, "Close search");
    command(&mut harness, Key::D);
    command(&mut harness, Key::D);
    context_menu(&mut harness, "release-notes.md");
    screenshot(&mut harness, "text-menu");
}

#[test]
fn screenshots_of_the_dark_editor() {
    screenshots(ThemeChoice::Dark, "text-dark");
}

#[test]
fn screenshots_of_the_light_editor() {
    screenshots(ThemeChoice::Light, "text-light");
}

#[test]
fn screenshots_of_the_contrast_editor() {
    screenshots(ThemeChoice::HighContrast, "text-contrast");
}
