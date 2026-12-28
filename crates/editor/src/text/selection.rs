//! Where the carets are and what is selected.
use super::grapheme::{is_boundary, snap_forward};
use std::ops::Range;

/// Two byte offsets. The caret is at `head`; both are the same without a
/// selected text. They always lie between characters as people see them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    pub fn caret(offset: usize) -> Self {
        Self {
            anchor: offset,
            head: offset,
        }
    }

    pub fn range(self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
}

impl From<Range<usize>> for Selection {
    fn from(range: Range<usize>) -> Self {
        Self {
            anchor: range.start,
            head: range.end,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditError {
    EmptySelections,
    InvalidPrimary,
    InvalidBoundary(usize),
    FragmentCount,
    StaleComposition,
    InvalidIndentation,
}

/// Selections in the order of the text, which never overlap. One of them is the
/// primary one: the last to be made, and the one that stays in view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionSet {
    selections: Vec<Selection>,
    primary: usize,
}

impl SelectionSet {
    pub fn new(
        text: &str,
        mut selections: Vec<Selection>,
        primary: usize,
    ) -> Result<Self, EditError> {
        if selections.is_empty() {
            return Err(EditError::EmptySelections);
        }
        let chosen = *selections.get(primary).ok_or(EditError::InvalidPrimary)?;
        for offset in selections.iter().flat_map(|one| [one.anchor, one.head]) {
            if !is_boundary(text, offset) {
                return Err(EditError::InvalidBoundary(offset));
            }
        }
        selections.sort_by_key(|selection| {
            let range = selection.range();
            (range.start, range.end)
        });
        let mut merged: Vec<Selection> = Vec::with_capacity(selections.len());
        let mut primary = None;
        for selection in selections {
            let mut selection = selection;
            let is_primary = primary.is_none() && selection == chosen;
            if let Some(previous) = merged.last().copied() {
                let (left, right) = (previous.range(), selection.range());
                // Selections that only touch are distinct. A caret at the edge
                // of one belongs to it, or it would insert a second time.
                let overlaps = right.start < left.end
                    || (right.start == left.end && (left.is_empty() || right.is_empty()));
                if overlaps {
                    merged.pop();
                    let direction = if is_primary { selection } else { previous };
                    let range = left.start..left.end.max(right.end);
                    selection = Selection::from(range);
                    if direction.head < direction.anchor {
                        std::mem::swap(&mut selection.anchor, &mut selection.head);
                    }
                }
            }
            if is_primary {
                primary = Some(merged.len());
            }
            merged.push(selection);
        }
        Ok(Self {
            selections: merged,
            primary: primary.expect("the primary selection is one of them"),
        })
    }

    /// The same after an edit, in which what was inserted can have joined with
    /// its neighbors, as an accent does. Moves out of such a character.
    pub(super) fn beside(
        text: &str,
        mut selections: Vec<Selection>,
        primary: usize,
    ) -> Result<Self, EditError> {
        for selection in &mut selections {
            selection.anchor = snap_forward(text, selection.anchor);
            selection.head = snap_forward(text, selection.head);
        }
        Self::new(text, selections, primary)
    }

    pub fn all(&self) -> &[Selection] {
        &self.selections
    }

    pub fn primary_index(&self) -> usize {
        self.primary
    }

    pub fn primary(&self) -> Selection {
        self.selections[self.primary]
    }
}
