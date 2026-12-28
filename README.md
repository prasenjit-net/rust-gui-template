<!-- template:begin -->
# Rust GUI template

[![CI](https://github.com/prasenjit-net/rust-gui-template/actions/workflows/ci.yml/badge.svg)](https://github.com/prasenjit-net/rust-gui-template/actions/workflows/ci.yml)

A desktop app to begin your own from: a finished window in Rust and
[egui](https://github.com/emilk/egui), with a theme, a component gallery, tests, installers for
macOS, Windows and Linux, and the workflows that build and release them.

## Start a project

1. Press **Use this template** on GitHub and clone your new repository.
2. Give it a name:

   ```sh
   cargo xtask init "Paper Boat" --owner your-github-name --description "Plans for paper boats"
   ```

   This renames the app, package, crates, bundle and installer everywhere, gives the Windows
   installer an id of its own, and removes what only the template needs, such as this part of the
   README. `cargo xtask --help` lists the options.
3. Look at the result with `cargo run`, then commit it.

Next, check who holds the copyright in [LICENSE](LICENSE), which is MIT until you change it, draw
your icon in [tools/gen_app_icon.py](tools/gen_app_icon.py), and replace the example.

## What is inside

| | |
| --- | --- |
| **Window** | Sidebar, tabs, details and log panes that resize and are remembered; menus, command palette, shortcuts, status line |
| **Look** | Dark, light and high contrast themes with tested contrast, two row heights, reduced motion; rules in [docs/DESIGN.md](docs/DESIGN.md) |
| **Components** | Buttons, switches, segments, fields, rows with menus, tree, editable table, badges, progress, charts, toasts, dialogs, 31 icons |
| **Editor** | Text files in tabs: several carets, folding, colors for 22 languages, find and replace, input methods, screen readers; a crate of its own |
| **Behavior** | Unsaved changes are asked about, deleting offers Undo, files are saved atomically, slow work runs in the background and can be cancelled |
| **Command line** | `check` as an example command with switches, exit codes and JSON output |
| **Tests** | Clicking and typing through the whole window without a display, and screenshots of every page |
| **CI** | Format, Clippy, tests on three systems, dependency licenses and advisories |
| **Release** | One button for `.dmg`, `.msi`, `.exe`, `.deb` and `.rpm` with checksums, and a Homebrew cask if you want one |
| **Editors** | VS Code, Lumen, EditorConfig, and AGENTS.md for coding agents |

![The gallery of components in the light theme](docs/screenshots/controls-light.png)

The example is a checklist. To replace it, begin with [crates/core](crates/core), which holds the
document and its file format, then `src/ui/checklist.rs` and `src/ui/details.rs`. The gallery in
`src/ui/gallery` can stay as a reference or go. If your app has no use for text files,
[CONTRIBUTING.md](CONTRIBUTING.md) says how to take the editor out.

![The text editor in the dark theme](docs/screenshots/text-dark.png)

---

What follows is the README of the new project.

<!-- template:end -->
# Starter

A desktop app built with Rust and egui

![The window in the dark theme](docs/screenshots/checklist-dark.png)

## Install

Download the file for your system from [Releases](../../releases):

| System | File |
| --- | --- |
| macOS (Apple silicon) | `.dmg` |
| Windows | `.msi`, or `.exe` to run without installing |
| Debian, Ubuntu | `.deb` |
| Fedora, openSUSE | `.rpm` |

The builds are not signed by Apple or Microsoft, so both systems warn at the first start. On macOS,
allow the app under System Settings > Privacy & Security. On Windows, choose More info, then Run
anyway.

## Use

Open a checklist or a text file with **File > Open**, or name it on the command line:

```sh
starter samples/launch-plan.json
starter samples/release-notes.md
starter --theme light --fresh        # without your settings and last session
```

⌘K, or Ctrl+K outside of macOS, finds every command, page and item. The menus show the other
shortcuts.

Text files each get a tab, up to a size of 2 MB. In them, ⌘ stands for Ctrl outside of macOS:

| To | Press |
| --- | --- |
| Find, replace | ⌘F, ⌘R |
| Add a caret | Alt and a click |
| Add one above or below | ⌘⌥↑ and ⌘⌥↓ on macOS, Ctrl+Alt on Windows, Shift+Alt on Linux |
| Select a block of columns | Shift+Alt and drag |
| Select the word, then the next one like it | ⌘D |
| Select all like it | ⇧⌘L |
| Put a caret at the end of every selected line | Shift+Alt+I |
| Leave the text, so that Tab moves on | Escape |

`check` reports on a checklist without opening a window, for scripts and CI:

```sh
starter check samples/launch-plan.json                  # everything in it
starter check samples/launch-plan.json --open-only      # what is left to do
starter check samples/launch-plan.json --fail-if-open   # exit code 1 if something is left
starter check samples/launch-plan.json --format json    # for other programs
```

## Build

You need [Rust](https://rustup.rs). On Linux, the window needs the usual X11 or Wayland libraries,
which desktops come with.

```sh
cargo run              # the app
make check             # format, Clippy and tests, like CI
make help              # everything else
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains how the code is laid out and how to release.

## License

[MIT](LICENSE). The fonts have licenses of their own, in [assets/fonts](assets/fonts);
`starter licenses` shows all of them.
