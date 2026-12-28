# Guidelines for coding agents

A native desktop app in Rust with egui (eframe 0.38). [CONTRIBUTING.md](CONTRIBUTING.md) has the
layout of the code and recipes for common changes; [docs/DESIGN.md](docs/DESIGN.md) has the rules
for the look. Read the one that applies before you change something.

## Rules

- `crates/core` has no egui and no window code. `src/ui` never reads or writes files, opens native
  dialogs or starts threads: it returns a `Command`, and `App::apply` acts on it.
- `crates/editor` knows nothing about the app: what it needs to know goes into its `Options`, and
  `crates/editor/src/text` has no egui either.
- Take every color, size and font from `src/ui/theme.rs`, and every control from
  `src/ui/widgets.rs`. No hex values elsewhere. A new pair of colors gets a contrast test.
- Everything that can be clicked needs a name for screen readers (`widget_info`, or `named`). The
  tests find controls by the same names.
- Lay out with rectangles and `widgets::line`, which cuts long text off. Nothing may overlap or
  vanish at 680×460, the smallest window.
- Never block a frame. Slow work goes through `src/app/task.rs`.
- Ask only before losing work. Offer Undo for what can be undone.
- Comments say why, not what. No `unwrap` outside of tests; `expect` says what must hold.
- `docs`, the gallery and the tests change together with the code.

## Before you finish

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

After a change to the window, run `make screenshots` and look at the pictures in
`target/screenshots`, in both the dark and the light theme.

Do not edit version numbers by hand; `cargo xtask bump-version` keeps the three files that contain
them in step. Never change the `UpgradeCode` in `packaging/windows/installer.wxs`.
