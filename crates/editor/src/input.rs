//! What the pointer, the keyboard and input methods do to the text.
use crate::{
    Editor, Geometry,
    text::{Buffer, Clipboard, Composition, Direction, Selection},
};
use egui::{Event, Id, ImeEvent, Key, Modifiers, PointerButton, Pos2, Rect, Response, Ui};
use std::sync::Arc;

/// A selection being made with the pointer.
#[derive(Clone)]
pub(crate) enum Drag {
    /// From here, next to the selections there were before.
    Range {
        anchor: usize,
        others: Vec<Selection>,
    },
    /// A block across rows, from this place relative to the text.
    Block(egui::Vec2),
}

/// What was copied last, shared by all editors.
fn clipboard_id() -> Id {
    Id::unique("editor-clipboard")
}

fn copied(ui: &Ui) -> Option<Arc<Clipboard>> {
    ui.data(|data| data.get_temp(clipboard_id()))
}

fn copy(ui: &Ui, clipboard: Clipboard) {
    ui.ctx().copy_text(clipboard.text().to_owned());
    ui.data_mut(|data| data.insert_temp(clipboard_id(), Arc::new(clipboard)));
}

const BETWEEN: &str = "offsets from the layout lie between characters";

impl Editor {
    /// Returns whether the text changed.
    pub(crate) fn handle_input(
        &mut self,
        ui: &Ui,
        response: &Response,
        clip: Rect,
        origin: Pos2,
        buffer: &mut Buffer,
    ) -> bool {
        let before = buffer.revision();
        let id = response.id;
        let has_focus = |ui: &Ui| ui.memory(|memory| memory.has_focus(id));
        if !ui.is_enabled() || !ui.input(|input| input.focused) {
            self.rest(buffer);
            return false;
        }
        let stale = |composition: &mut Composition| !composition.is_current(buffer);
        self.composition.take_if(stale);

        // On macOS, Alt+Shift+I also types a dead accent, sometimes a frame later.
        let events = ui.input(|input| input.events.clone());
        let line_ends = events.iter().any(|event| {
            matches!(event, Event::Key { key: Key::I, pressed: true, modifiers, .. }
                if modifiers.alt && modifiers.shift)
        });
        let mut dead_key = std::mem::take(&mut self.dead_key) || line_ends;
        for event in events {
            if let Event::PointerButton { pressed: true, .. }
            | Event::Text(_)
            | Event::Paste(_)
            | Event::Cut
            | Event::Ime(_) = event
            {
                self.columns = None;
            }
            if let Event::PointerButton { pressed: true, .. }
            | Event::Copy
            | Event::Cut
            | Event::Paste(_)
            | Event::Ime(_) = event
            {
                buffer.break_undo_group();
            }
            match event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers,
                    // Not if a menu or a dialog is in front of the text.
                } if response.contains_pointer() && clip.contains(pos) => {
                    response.request_focus();
                    let geometry = self.geometry(ui, buffer, origin);
                    self.press(&geometry, pos, modifiers, buffer);
                    if self.composition.take().is_some() {
                        ui.memory_mut(egui::Memory::interrupt_ime);
                    }
                }
                Event::PointerButton {
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers,
                    ..
                } => {
                    if self.drag.take().is_some() && !modifiers.alt {
                        if response.triple_clicked() {
                            select_line(buffer);
                        } else if response.double_clicked() {
                            // From a caret, this selects the word.
                            buffer.select_next_occurrence();
                        }
                    }
                }
                Event::PointerMoved(pos) if self.drag.is_some() => {
                    let geometry = self.geometry(ui, buffer, origin);
                    self.drag_to(&geometry, self.within_reach(pos, clip), buffer);
                }
                Event::AccessKitActionRequest(_) => {
                    let geometry = self.geometry(ui, buffer, origin);
                    if crate::accessibility::apply(response, &event, &geometry, buffer) {
                        self.composition = None;
                    }
                }
                _ if !has_focus(ui) => {}
                Event::Ime(event) => self.compose(event, buffer),
                _ if self.composition.is_some() => {
                    if matches!(
                        event,
                        Event::Key {
                            key: Key::Escape,
                            pressed: true,
                            ..
                        }
                    ) {
                        self.composition = None;
                    }
                }
                Event::Copy => copy(ui, buffer.copy()),
                Event::Cut => copy(ui, buffer.cut().expect(BETWEEN)),
                Event::Paste(text) => {
                    self.drag = None;
                    let copied = copied(ui);
                    buffer.paste(&text, copied.as_deref()).expect(BETWEEN);
                }
                Event::Text(text) if dead_key && matches!(&*text, "ˆ" | "^" | "\u{302}") => {
                    dead_key = false;
                }
                Event::Text(text) => {
                    self.drag = None;
                    self.type_text(&text, ui.input(|input| input.time), buffer);
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    self.drag = None;
                    self.press_key(ui, response, key, modifiers, origin, buffer);
                }
                _ => {}
            }
        }
        if !ui.input(|input| input.pointer.primary_down()) {
            self.drag = None;
        } else if self.drag.is_some()
            && let Some(pointer) = ui.input(|input| input.pointer.latest_pos())
            && !clip.contains(pointer)
        {
            // Go on for as long as the pointer is held outside.
            let geometry = self.geometry(ui, buffer, origin);
            self.drag_to(&geometry, self.within_reach(pointer, clip), buffer);
            ui.ctx().request_repaint();
        }
        if has_focus(ui) {
            self.dead_key = line_ends && dead_key;
        } else {
            self.rest(buffer);
        }
        before != buffer.revision()
    }

    /// The keyboard is elsewhere: end whatever was going on.
    fn rest(&mut self, buffer: &mut Buffer) {
        buffer.break_undo_group();
        self.drag = None;
        self.columns = None;
        self.composition = None;
        self.dead_key = false;
    }

    /// Scrolls by at most a row in each frame while dragging out of the view.
    fn within_reach(&self, pointer: Pos2, clip: Rect) -> Pos2 {
        clip.expand(self.options.line_height).clamp(pointer)
    }

    fn press(
        &mut self,
        geometry: &Geometry,
        pointer: Pos2,
        modifiers: Modifiers,
        buffer: &mut Buffer,
    ) {
        // The layout can have composed text that is about to go away.
        let byte = crate::text::snap_back(buffer.text(), geometry.byte_at(pointer));
        let mut others = Vec::new();
        let mut anchor = byte;
        if modifiers.alt && modifiers.shift {
            self.drag = Some(Drag::Block(pointer - geometry.origin));
            let caret = vec![Selection::caret(byte)];
            buffer.set_selections(caret, 0).expect(BETWEEN);
            return;
        } else if modifiers.alt {
            others = buffer.selections().all().to_vec();
        } else if modifiers.shift {
            anchor = buffer.selections().primary().anchor;
        }
        let mut selections = others.clone();
        selections.push(Selection { anchor, head: byte });
        let primary = others.len();
        buffer.set_selections(selections, primary).expect(BETWEEN);
        self.drag = Some(Drag::Range { anchor, others });
    }

    fn drag_to(&mut self, geometry: &Geometry, pointer: Pos2, buffer: &mut Buffer) {
        let (selections, primary) = match &self.drag {
            None => return,
            Some(Drag::Range { anchor, others }) => {
                let mut selections = others.clone();
                selections.push(Selection {
                    anchor: *anchor,
                    head: geometry.byte_at(pointer),
                });
                (selections, others.len())
            }
            Some(Drag::Block(start)) => block(geometry, geometry.origin + *start, pointer),
        };
        // The text may be another one since the drag began.
        if buffer.set_selections(selections, primary).is_err() {
            self.drag = None;
        }
    }

    fn compose(&mut self, event: ImeEvent, buffer: &mut Buffer) {
        match event {
            ImeEvent::Preedit { text, .. } if text.is_empty() => self.composition = None,
            ImeEvent::Preedit { text, .. } if !text.contains(['\r', '\n']) => {
                self.composition
                    .get_or_insert_with(|| Composition::begin(buffer))
                    .update(text);
            }
            ImeEvent::Commit(text) if !text.contains(['\r', '\n']) => {
                // Emoji pickers commit without composing first.
                let composition = self.composition.take();
                let composition = composition.unwrap_or_else(|| Composition::begin(buffer));
                // One for a text that has changed since is dropped.
                let _ = composition.commit(buffer, &text);
            }
            ImeEvent::DeleteSurrounding {
                before_chars,
                after_chars,
            } => {
                let deleted = buffer.delete_around(before_chars, after_chars);
                deleted.expect(BETWEEN);
            }
            _ => {}
        }
    }

    fn type_text(&mut self, text: &str, time: f64, buffer: &mut Buffer) {
        let mut letters = text.chars();
        if self.options.close_pairs
            && let (Some(letter), None) = (letters.next(), letters.next())
        {
            if matches!(letter, ')' | ']' | '}' | '\'' | '"' | '`') && buffer.skip_closing(letter) {
                return;
            }
            let close = match letter {
                '(' => Some(')'),
                '[' => Some(']'),
                '{' => Some('}'),
                '\'' | '"' | '`' if quote_opens(buffer, letter) => Some(letter),
                _ => None,
            };
            if let Some(close) = close {
                buffer.break_undo_group();
                buffer.insert_pair(letter, close).expect(BETWEEN);
                return;
            }
        }
        buffer.type_text(text, time).expect(BETWEEN);
    }

    fn press_key(
        &mut self,
        ui: &Ui,
        response: &Response,
        key: Key,
        modifiers: Modifiers,
        origin: Pos2,
        buffer: &mut Buffer,
    ) {
        // Letters come as text too, and must not end a step of the history.
        let edits = [
            Key::Enter,
            Key::Tab,
            Key::Escape,
            Key::Backspace,
            Key::Delete,
        ];
        let moves = [
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowDown,
            Key::Home,
            Key::End,
            Key::PageUp,
            Key::PageDown,
        ];
        if modifiers.command || edits.contains(&key) || moves.contains(&key) {
            buffer.break_undo_group();
        }
        if self.move_or_select(ui, key, modifiers, origin, buffer) {
            return;
        }
        let plain = !modifiers.command && !modifiers.alt && !modifiers.ctrl;
        let direction = match key {
            Key::ArrowLeft | Key::Backspace => Direction::Backward,
            _ => Direction::Forward,
        };
        match key {
            Key::Z if modifiers.command && modifiers.shift => {
                buffer.redo();
            }
            Key::Z if modifiers.command => {
                buffer.undo();
            }
            Key::Y if modifiers.command => {
                buffer.redo();
            }
            Key::A if modifiers.command => buffer.select_all(),
            Key::ArrowLeft | Key::ArrowRight if plain => {
                buffer.move_horizontal(direction, modifiers.shift);
            }
            Key::Backspace | Key::Delete if plain => {
                buffer.delete_graphemes(direction).expect(BETWEEN);
            }
            Key::Enter if !modifiers.command => {
                let indentation = self.options.indentation.effective(buffer.text());
                let lines = indentation.newline_fragments(buffer.text(), buffer.selections());
                let lines: Vec<_> = lines.iter().map(String::as_str).collect();
                buffer.replace_selections(&lines).expect(BETWEEN);
            }
            Key::Escape => {
                let caret = buffer.selections().primary();
                if buffer.selections().all().len() > 1 {
                    buffer.set_selections(vec![caret], 0).expect(BETWEEN);
                } else {
                    // Tab belongs to the text, so there has to be another way
                    // out for the keyboard.
                    response.surrender_focus();
                }
            }
            _ => {}
        }
    }
}

/// The whole line of the caret, with its line break.
fn select_line(buffer: &mut Buffer) {
    let text = buffer.text();
    let line = line_with_break(text, buffer.selections().primary().head);
    buffer
        .set_selections(vec![line.into()], 0)
        .expect("lines begin between characters");
}

pub(crate) fn line_with_break(text: &str, byte: usize) -> std::ops::Range<usize> {
    let end = text[byte..].find('\n');
    let end = end.map_or(text.len(), |length| byte + length + 1);
    crate::text::line_start(text, byte)..end
}

/// Whether a quote begins something here, rather than being an apostrophe.
fn quote_opens(buffer: &Buffer, quote: char) -> bool {
    buffer.selections().all().iter().all(|selection| {
        let range = selection.range();
        let before = buffer.text()[..range.start].chars().next_back();
        let after = buffer.text()[range.end..].chars().next();
        !range.is_empty()
            || before.is_none_or(|letter| !letter.is_alphanumeric() && letter != '\\')
                && after.is_none_or(|letter| {
                    letter.is_whitespace() || ")]},;".contains(letter) || letter == quote
                })
    })
}

/// One selection in each row between two corners.
fn block(geometry: &Geometry, start: Pos2, end: Pos2) -> (Vec<Selection>, usize) {
    let (first, last) = (geometry.row_at(start.y), geometry.row_at(end.y));
    let rows = first.min(last)..=first.max(last);
    let selections = rows.clone().map(|row| {
        let center = geometry.row(row).center().y;
        let at = |x: f32| geometry.byte_at(Pos2::new(x, center));
        Selection {
            anchor: at(start.x),
            head: at(end.x),
        }
    });
    (selections.collect(), last - rows.start())
}
