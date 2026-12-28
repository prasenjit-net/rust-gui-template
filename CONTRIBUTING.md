# Contributing

## Work on it

```sh
cargo run -- --fresh samples/launch-plan.json   # leaves your own settings alone
make check                                      # what CI checks; run it before you push
make screenshots                                # pictures of every page in target/screenshots
```

`make` is only a list of short names. On Windows, run the commands in the [Makefile](Makefile)
directly.

## Where things are

| Folder | What it does |
| --- | --- |
| `crates/core` | The document, its rules and its file format. Knows nothing about windows. |
| `crates/editor` | The text editor, for any egui app. `src/text/` has the text, its carets and its history, and knows nothing about windows either. |
| `src/app.rs` | The state of the app, and `Command`: everything that can be done to it. |
| `src/app/` | Text files, notices, background tasks, and tests that drive the whole window. |
| `src/ui/` | Draws the state and returns commands. |
| `src/ui/theme.rs`, `widgets.rs`, `icons.rs` | The colors, components and icons that all pages share. |
| `src/ui/gallery/` | Every component in every state. |
| `src/platform/` | What differs between systems: fonts, console, macOS window buttons. |
| `src/cli.rs`, `src/check.rs` | The command line. |
| `xtask/` | Chores: the macOS bundle and version numbers. |
| `packaging/` | The Windows installer and the Linux menu entry. |

One frame goes like this: `App::show` takes in results from the background, reads shortcuts, and
draws the window. Whatever was clicked comes back as a list of `Command`s, and `App::apply` carries
them out. Menus, shortcuts, buttons and the palette therefore always do the same thing.

## Common changes

**A command:** add it to `Command` and `App::apply` in `src/app.rs`, and to `menus` in
`src/ui/title.rs`. The palette lists it by itself. A shortcut goes into `App::shortcut` as well.

**A page:** add it to `Page` in `src/app.rs` and to `page` in `src/ui/mod.rs`.

**A setting:** add a field to `Settings` or `Appearance` in `src/settings.rs`, and a row to
`settings_form` in `src/ui/dialog.rs`. Older settings files keep working, because missing fields
get their default.

**A language for the editor:** describe it in
[crates/editor/syntaxes](crates/editor/syntaxes/README.md).

**An option or key of the editor:** options are in `Options` in `crates/editor/src/lib.rs`, with a
switch on the gallery page. Keys that move or select are in `commands.rs` there, and those that
change the text in `input.rs`. What they do belongs to `Buffer`, with a test on plain text.

**A component or color:** read [docs/DESIGN.md](docs/DESIGN.md) first, and add the component to the
gallery.

**Something slow:** run it with `Task::start`. Nothing that `ui` calls may wait for a file or the
network.

## Without the editor

Remove `crates/editor`, `src/app/files.rs`, `src/app/tests/text_files.rs`, `src/ui/editor.rs` and
`src/ui/gallery/editor.rs`, and the two entries for the crate in `Cargo.toml`. The compiler then
points at what is left: the pages `File` and `Editor`, the commands `NewText`, `Undo`, `Redo` and
`Find`, `Next::Close`, the `syntax` colors, and the setting for the text size.

## Release

Run **Release** from the Actions page, on the default branch:

| Switch | Effect |
| --- | --- |
| `bump` | Which part of the version to increase |
| `publish` | Off builds the packages without releasing them |
| `homebrew` | Also updates a cask in the repository `homebrew-tap` of the same owner |

It tests and packages the app on every system first. Only if all of that works does it commit the
new version, tag it, and publish the release. If the default branch is protected, let GitHub
Actions push to it.

For `homebrew`, create the repository `homebrew-tap` and a token that may write to it, and store the
token as the secret `HOMEBREW_TAP_TOKEN`.

To try the installers of a branch, run **CI** by hand with `package` switched on.
