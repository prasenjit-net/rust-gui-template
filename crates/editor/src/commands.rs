//! The keys that move and select. Those that depend on rows use the layout.
use crate::{
    Editor, Geometry,
    text::{Buffer, Direction, Selection, SelectionSet, line_end, line_start},
};
use egui::{Key, Modifiers, Pos2, Ui};

/// How far to the right each caret was when it began to move up or down, so
/// that a short line in between does not pull it to the left for good.
pub(crate) struct Columns {
    revision: u64,
    selections: SelectionSet,
    columns: Vec<f32>,
}

const BETWEEN: &str = "offsets from the layout lie between characters";
const MAC: bool = cfg!(target_os = "macos");

impl Editor {
    /// Returns whether the key was one of these.
    pub(crate) fn move_or_select(
        &mut self,
        ui: &Ui,
        key: Key,
        modifiers: Modifiers,
        origin: Pos2,
        buffer: &mut Buffer,
    ) -> bool {
        let vertical = [Key::ArrowUp, Key::ArrowDown, Key::PageUp, Key::PageDown];
        if !vertical.contains(&key) {
            self.columns = None;
        }
        let primary = buffer.selections().primary_index();
        let direction = match key {
            Key::ArrowLeft | Key::Backspace | Key::Home => Direction::Backward,
            _ => Direction::Forward,
        };
        let forward = matches!(direction, Direction::Forward);
        let extend = modifiers.shift;
        // ⌘ and an arrow go where Home and End do elsewhere.
        let to_edge = MAC && modifiers.mac_cmd && !modifiers.alt;
        match key {
            Key::Backspace | Key::Delete if to_edge => {
                let text = buffer.text();
                let edge = |selection: &Selection| Selection {
                    head: edge_of_line(text, selection.head, forward),
                    ..*selection
                };
                let selections = buffer.selections().all().iter().map(|selection| {
                    if selection.range().is_empty() {
                        edge(selection)
                    } else {
                        *selection
                    }
                });
                let selections = selections.collect();
                let deleted = buffer.replace_ranges(selections, primary, &[""]);
                deleted.expect(BETWEEN);
            }
            Key::ArrowLeft | Key::ArrowRight if by_word(modifiers) => {
                buffer.move_word(direction, extend);
            }
            Key::Backspace | Key::Delete if by_word(modifiers) => {
                buffer.delete_word(direction).expect(BETWEEN);
            }
            Key::Home | Key::End => {
                move_heads(buffer, extend, |text, head| match forward {
                    _ if !modifiers.command => edge_of_line(text, head, forward),
                    true => text.len(),
                    false => 0,
                });
            }
            Key::ArrowLeft | Key::ArrowRight if to_edge => {
                move_heads(buffer, extend, |text, head| {
                    edge_of_line(text, head, forward)
                });
            }
            Key::ArrowUp if to_edge => move_heads(buffer, extend, |_, _| 0),
            Key::ArrowDown if to_edge => move_heads(buffer, extend, |text, _| text.len()),
            Key::D if modifiers.command && !modifiers.alt && !modifiers.shift => {
                buffer.select_next_occurrence();
            }
            Key::L if modifiers.command && modifiers.shift && !modifiers.alt => {
                buffer.select_all_occurrences();
            }
            Key::I if modifiers.alt && modifiers.shift && !modifiers.command => {
                buffer.select_line_ends();
            }
            Key::Tab if !modifiers.command && !modifiers.alt && !modifiers.ctrl => {
                let step = self.options.indentation.effective(buffer.text()).unit();
                let mut selections = buffer.selections().all().iter();
                let selected = selections.any(|selection| !selection.range().is_empty());
                let done = if extend || selected {
                    buffer.indent_lines(&step, extend)
                } else {
                    buffer.replace_selections(&[&step])
                };
                done.expect(BETWEEN);
            }
            Key::ArrowUp | Key::ArrowDown if adds_caret(modifiers) => {
                self.add_caret(ui, key == Key::ArrowDown, origin, buffer);
            }
            Key::ArrowUp | Key::ArrowDown if !modifiers.alt && !modifiers.ctrl => {
                self.move_rows(
                    ui,
                    if forward_row(key) { 1 } else { -1 },
                    extend,
                    origin,
                    buffer,
                );
            }
            Key::PageUp | Key::PageDown => {
                let rows = (ui.clip_rect().height() / self.options.line_height) as isize;
                let rows = (rows - 1).max(1);
                let rows = if forward_row(key) { rows } else { -rows };
                self.move_rows(ui, rows, extend, origin, buffer);
            }
            _ => return false,
        }
        true
    }

    fn move_rows(&mut self, ui: &Ui, rows: isize, extend: bool, origin: Pos2, buffer: &mut Buffer) {
        let geometry = self.geometry(ui, buffer, origin);
        let columns = self.columns_of(buffer, &geometry);
        let selections = buffer.selections().all().iter().zip(&columns);
        let selections = selections.map(|(selection, column)| {
            let head = in_row(&geometry, selection.head, rows, *column);
            // At the first and last row, go on to the edge of the text.
            let head = head.unwrap_or(if rows > 0 { buffer.text().len() } else { 0 });
            let anchor = if extend { selection.anchor } else { head };
            Selection { anchor, head }
        });
        let selections: Vec<_> = selections.collect();
        let primary = buffer.selections().primary_index();
        let moved = buffer.set_selections(selections.clone(), primary);
        moved.expect(BETWEEN);
        self.remember(buffer, &selections, &columns);
    }

    /// One more caret above or below the primary one.
    fn add_caret(&mut self, ui: &Ui, below: bool, origin: Pos2, buffer: &mut Buffer) {
        let geometry = self.geometry(ui, buffer, origin);
        let mut columns = self.columns_of(buffer, &geometry);
        let set = buffer.selections();
        let column = columns[set.primary_index()];
        let rows = if below { 1 } else { -1 };
        if let Some(byte) = in_row(&geometry, set.primary().head, rows, column) {
            let mut selections = set.all().to_vec();
            let primary = selections.len();
            selections.push(Selection::caret(byte));
            columns.push(column);
            let added = buffer.set_selections(selections.clone(), primary);
            added.expect(BETWEEN);
            self.remember(buffer, &selections, &columns);
        }
    }

    fn columns_of(&self, buffer: &Buffer, geometry: &Geometry) -> Vec<f32> {
        match &self.columns {
            Some(known)
                if known.revision == buffer.revision()
                    && known.selections == *buffer.selections() =>
            {
                known.columns.clone()
            }
            _ => {
                let carets = buffer.selections().all().iter();
                let left = |caret: &Selection| geometry.caret(caret.head).left();
                carets
                    .map(|caret| left(caret) - geometry.origin.x)
                    .collect()
            }
        }
    }

    /// `made` has the columns' selections in their order, which can differ from
    /// that in the text. Once some have merged, the columns begin anew.
    fn remember(&mut self, buffer: &Buffer, made: &[Selection], columns: &[f32]) {
        let all = buffer.selections().all();
        let column = |selection: &Selection| {
            let index = made.iter().position(|one| one == selection)?;
            Some(columns[index])
        };
        let columns: Option<Vec<_>> = all.iter().map(column).collect();
        self.columns = columns
            .filter(|_| all.len() == made.len())
            .map(|columns| Columns {
                revision: buffer.revision(),
                selections: buffer.selections().clone(),
                columns,
            });
    }
}

fn forward_row(key: Key) -> bool {
    matches!(key, Key::ArrowDown | Key::PageDown)
}

fn edge_of_line(text: &str, byte: usize, end: bool) -> usize {
    if end {
        line_end(text, byte)
    } else {
        line_start(text, byte)
    }
}

fn move_heads(buffer: &mut Buffer, extend: bool, to: impl Fn(&str, usize) -> usize) {
    let selections = buffer.selections().all().iter().map(|selection| {
        let head = to(buffer.text(), selection.head);
        let anchor = if extend { selection.anchor } else { head };
        Selection { anchor, head }
    });
    let selections = selections.collect();
    let primary = buffer.selections().primary_index();
    buffer
        .set_selections(selections, primary)
        .expect("lines begin and end between characters");
}

fn by_word(modifiers: Modifiers) -> bool {
    if MAC {
        modifiers.alt && !modifiers.mac_cmd && !modifiers.ctrl
    } else {
        modifiers.ctrl && !modifiers.alt
    }
}

/// What other editors use for this on each system.
fn adds_caret(modifiers: Modifiers) -> bool {
    if MAC {
        modifiers.mac_cmd && modifiers.alt && !modifiers.shift
    } else if cfg!(target_os = "windows") {
        modifiers.ctrl && modifiers.alt && !modifiers.shift
    } else {
        modifiers.shift && modifiers.alt && !modifiers.ctrl
    }
}

/// The place in the same column some rows further; None beyond the text.
fn in_row(geometry: &Geometry, byte: usize, rows: isize, column: f32) -> Option<usize> {
    let row = geometry.row_of(byte);
    let last = geometry.row_count() - 1;
    let target = row.saturating_add_signed(rows).min(last);
    let center = geometry.row(target).center().y;
    (target != row).then(|| geometry.byte_at(Pos2::new(geometry.origin.x + column, center)))
}
