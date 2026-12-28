//! Text that an input method is still composing, such as Japanese or an accent.
use super::{Buffer, EditError, SelectionSet};
use std::ops::Range;

/// What is being composed is shown at the primary caret, but only enters the
/// text when it is committed, then at every caret at once. The widget gives it
/// up when the focus, the text or a caret changes.
pub struct Composition {
    revision: u64,
    selections: SelectionSet,
    preedit: String,
}

impl Composition {
    pub fn begin(buffer: &Buffer) -> Self {
        Self {
            revision: buffer.revision(),
            selections: buffer.selections().clone(),
            preedit: String::new(),
        }
    }

    pub fn is_current(&self, buffer: &Buffer) -> bool {
        self.revision == buffer.revision() && self.selections == *buffer.selections()
    }

    pub fn update(&mut self, preedit: String) {
        self.preedit = preedit;
    }

    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    /// What the composed text stands in for.
    pub fn replaced(&self) -> Range<usize> {
        self.selections.primary().range()
    }

    pub fn commit(self, buffer: &mut Buffer, text: &str) -> Result<bool, EditError> {
        if !self.is_current(buffer) {
            return Err(EditError::StaleComposition);
        }
        // Nothing composed means cancelled; the selected text stays.
        if text.is_empty() {
            return Ok(false);
        }
        buffer.replace_selections(&[text])
    }
}
