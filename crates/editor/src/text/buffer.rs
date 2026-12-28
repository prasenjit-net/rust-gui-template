//! The text and its history.
use super::{
    EditError, Selection, SelectionSet,
    grapheme::{next_boundary, previous_boundary, snap_back, snap_forward},
};

/// Every step keeps the whole text, which is simple and fast enough for the
/// files this editor is for. Both limits bound the memory that it takes.
const HISTORY_STEPS: usize = 100;
const HISTORY_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy)]
pub enum Direction {
    Backward,
    Forward,
}

#[derive(Clone)]
struct Snapshot {
    text: String,
    selections: SelectionSet,
}

/// The text, where the carets are, and how it came to be. Every change to the
/// text goes through here and can be undone in one step.
pub struct Buffer {
    identity: u64,
    current: Snapshot,
    saved_text: String,
    revision: u64,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    typing: Option<TypingGroup>,
}

struct TypingGroup {
    revision: u64,
    selections: SelectionSet,
    time: f64,
}

/// A longer pause while typing starts a new step for Undo.
const TYPING_PAUSE_SECONDS: f64 = 1.0;

impl Buffer {
    pub fn new(text: String) -> Self {
        let selections = SelectionSet::new(&text, vec![Selection::caret(0)], 0)
            .expect("a text begins between characters");
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            identity: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            saved_text: text.clone(),
            current: Snapshot { text, selections },
            revision: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: None,
        }
    }

    pub fn text(&self) -> &str {
        &self.current.text
    }
    pub fn selections(&self) -> &SelectionSet {
        &self.current.selections
    }
    /// Different for every buffer, so that a new one is never taken for an old one.
    pub fn identity(&self) -> u64 {
        self.identity
    }
    /// Counts the changes of the text.
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Replace other places than the selected ones. Undo brings the selection
    /// back as it was before.
    pub fn replace_ranges(
        &mut self,
        selections: Vec<Selection>,
        primary: usize,
        fragments: &[&str],
    ) -> Result<bool, EditError> {
        let set = SelectionSet::new(self.text(), selections, primary)?;
        self.replace_set(&set, fragments)
    }
    pub fn is_dirty(&self) -> bool {
        self.current.text != self.saved_text
    }

    /// Call only after a successful save, never on a failed/cancelled write.
    pub fn mark_saved(&mut self) {
        self.break_undo_group();
        self.saved_text.clone_from(&self.current.text);
    }

    pub fn set_selections(
        &mut self,
        selections: Vec<Selection>,
        primary: usize,
    ) -> Result<(), EditError> {
        let selections = SelectionSet::new(self.text(), selections, primary)?;
        self.break_undo_group();
        self.current.selections = selections;
        Ok(())
    }

    /// The same for places that were calculated for an edit.
    pub(super) fn set_selections_beside(
        &mut self,
        selections: Vec<Selection>,
        primary: usize,
    ) -> Result<(), EditError> {
        let selections = SelectionSet::beside(self.text(), selections, primary)?;
        self.break_undo_group();
        self.current.selections = selections;
        Ok(())
    }

    /// Put the same fragment in place of every selection, or give each its own.
    /// Returns whether the text changed; if not, the history stays as it was too.
    pub fn replace_selections(&mut self, fragments: &[&str]) -> Result<bool, EditError> {
        self.replace_set(&self.selections().clone(), fragments)
    }

    /// What is typed without a pause is undone in one step. The time is in
    /// seconds and comes from the caller, as there is no clock in here.
    pub fn type_text(&mut self, text: &str, time: f64) -> Result<bool, EditError> {
        if text.is_empty() {
            return Ok(false);
        }
        let eligible = time.is_finite() && !text.contains(['\r', '\n']);
        let join = eligible
            && self.typing.as_ref().is_some_and(|group| {
                group.revision == self.revision
                    && group.selections == *self.selections()
                    && time >= group.time
                    && time - group.time <= TYPING_PAUSE_SECONDS
            });
        let changed = self.replace_set_with_history(&self.selections().clone(), &[text], join)?;
        if changed && eligible {
            self.typing = Some(TypingGroup {
                revision: self.revision,
                selections: self.selections().clone(),
                time,
            });
        }
        Ok(changed)
    }

    pub fn break_undo_group(&mut self) {
        self.typing = None;
    }

    pub fn replace_document(&mut self, text: &str) -> Result<bool, EditError> {
        let set = SelectionSet::new(
            self.text(),
            vec![Selection {
                anchor: 0,
                head: self.text().len(),
            }],
            0,
        )?;
        self.replace_set(&set, &[text])
    }

    pub fn select_all(&mut self) {
        let all = Selection::from(0..self.text().len());
        self.set_selections(vec![all], 0)
            .expect("a text begins and ends between characters");
    }

    pub fn move_horizontal(&mut self, direction: Direction, extend: bool) {
        let text = self.text();
        let selections = self
            .selections()
            .all()
            .iter()
            .map(|selection| {
                let range = selection.range();
                let head = if !extend && !range.is_empty() {
                    match direction {
                        Direction::Backward => range.start,
                        Direction::Forward => range.end,
                    }
                } else {
                    neighbor(text, selection.head, direction)
                };
                Selection {
                    anchor: if extend { selection.anchor } else { head },
                    head,
                }
            })
            .collect();
        self.set_selections(selections, self.selections().primary_index())
            .expect("neighbors lie between characters");
    }

    pub fn delete_graphemes(&mut self, direction: Direction) -> Result<bool, EditError> {
        let text = self.text();
        let selections = self
            .selections()
            .all()
            .iter()
            .map(|selection| {
                if selection.range().is_empty() {
                    Selection {
                        anchor: selection.anchor,
                        head: neighbor(text, selection.head, direction),
                    }
                } else {
                    *selection
                }
            })
            .collect();
        let set = SelectionSet::new(self.text(), selections, self.selections().primary_index())?;
        // Undo shall bring back the carets, not what was selected for this.
        self.replace_set(&set, &[""])
    }

    /// What some input methods ask for. Counts characters, not bytes.
    pub fn delete_around(&mut self, before: usize, after: usize) -> Result<bool, EditError> {
        let text = self.text();
        let around = |selection: &Selection| {
            let range = selection.range();
            let start = text[..range.start].char_indices().rev().take(before).last();
            let end = text[range.end..].char_indices().nth(after);
            let start = start.map_or(range.start, |(byte, _)| byte);
            let end = end.map_or(text.len(), |(byte, _)| range.end + byte);
            Selection {
                anchor: snap_back(text, start),
                head: snap_forward(text, end),
            }
        };
        let places = self.selections().all().iter().map(around).collect();
        self.replace_ranges(places, self.selections().primary_index(), &[""])
    }

    fn replace_set(
        &mut self,
        selections: &SelectionSet,
        fragments: &[&str],
    ) -> Result<bool, EditError> {
        self.replace_set_with_history(selections, fragments, false)
    }

    fn replace_set_with_history(
        &mut self,
        selections: &SelectionSet,
        fragments: &[&str],
        join: bool,
    ) -> Result<bool, EditError> {
        if fragments.len() != 1 && fragments.len() != selections.all().len() {
            return Err(EditError::FragmentCount);
        }
        let mut text = String::new();
        let mut carets = Vec::with_capacity(selections.all().len());
        let mut previous_end = 0;
        for (index, selection) in selections.all().iter().enumerate() {
            let range = selection.range();
            text.push_str(&self.text()[previous_end..range.start]);
            text.push_str(fragments[if fragments.len() == 1 { 0 } else { index }]);
            carets.push(Selection::caret(text.len()));
            previous_end = range.end;
        }
        text.push_str(&self.text()[previous_end..]);
        if text == self.text() {
            return Ok(false);
        }
        let selections = SelectionSet::beside(&text, carets, selections.primary_index())?;
        Ok(self.commit_snapshot_with_history(text, selections, join))
    }

    pub(super) fn commit_snapshot(&mut self, text: String, selections: SelectionSet) -> bool {
        self.commit_snapshot_with_history(text, selections, false)
    }

    fn commit_snapshot_with_history(
        &mut self,
        text: String,
        selections: SelectionSet,
        join: bool,
    ) -> bool {
        if text == self.text() {
            return false;
        }
        let previous = std::mem::replace(&mut self.current, Snapshot { text, selections });
        self.break_undo_group();
        if !join {
            self.undo.push(previous);
            let mut bytes: usize = self.undo.iter().map(|step| step.text.len()).sum();
            while self.undo.len() > HISTORY_STEPS || (bytes > HISTORY_BYTES && self.undo.len() > 1)
            {
                bytes -= self.undo.remove(0).text.len();
            }
        }
        self.redo.clear();
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn undo(&mut self) -> bool {
        self.break_undo_group();
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.current, previous));
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn redo(&mut self) -> bool {
        self.break_undo_group();
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.current, next));
        self.revision = self.revision.wrapping_add(1);
        true
    }
}

fn neighbor(text: &str, offset: usize, direction: Direction) -> usize {
    match direction {
        Direction::Backward => previous_boundary(text, offset),
        Direction::Forward => next_boundary(text, offset),
    }
}
