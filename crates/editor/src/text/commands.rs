//! Selecting the same text elsewhere, and working on whole lines.
use super::{
    Buffer, EditError, Selection, SelectionSet, grapheme::is_boundary, line_end, line_start,
    line_starts,
};
use std::{collections::BTreeSet, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

impl Buffer {
    /// Put a caret at the end of every line that is touched by a selection. One
    /// that ends where the next line begins does not touch that line.
    pub fn select_line_ends(&mut self) -> bool {
        let text = self.text();
        let ends: BTreeSet<_> = self
            .touched_lines()
            .into_iter()
            .map(|start| line_end(text, start))
            .collect();
        let head = line_end(text, line_start(text, self.selections().primary().head));
        let carets: Vec<_> = ends.into_iter().map(Selection::caret).collect();
        let last = carets.iter().rposition(|caret| caret.head <= head);
        let before = self.selections().clone();
        self.set_selections(carets, last.unwrap_or(0))
            .expect("lines end between characters");
        before != *self.selections()
    }

    /// Where the lines begin that a caret or a selection is in.
    fn touched_lines(&self) -> BTreeSet<usize> {
        let starts = line_starts(self.text());
        let line = |byte: usize| starts.partition_point(|start| *start <= byte) - 1;
        let mut touched = BTreeSet::new();
        for selection in self.selections().all() {
            let range = selection.range();
            let last = range.end.saturating_sub(1).max(range.start);
            touched.extend(&starts[line(range.start)..=line(last)]);
        }
        touched
    }

    /// Select the word at the caret, or once something is selected, also the next
    /// place with the same text. After the last one it goes on from the top.
    pub fn select_next_occurrence(&mut self) -> bool {
        let primary = self.selections().primary();
        let range = primary.range();
        if range.is_empty() {
            if let Some(word) = word_at(self.text(), primary.head) {
                return self.set_selections(vec![word.into()], 0).is_ok();
            }
            return false;
        }
        let matches = literal_ranges(self.text(), &self.text()[range.clone()]);
        let mut candidates = matches
            .iter()
            .filter(|candidate| candidate.start >= range.end)
            .chain(
                matches
                    .iter()
                    .filter(|candidate| candidate.start < range.end),
            );
        let next = candidates
            .find(|candidate| {
                !self
                    .selections()
                    .all()
                    .iter()
                    .any(|existing| overlaps(&existing.range(), candidate))
            })
            .cloned();
        let Some(next) = next else {
            return false;
        };
        let mut selections = self.selections().all().to_vec();
        let primary = selections.len();
        selections.push(next.into());
        self.set_selections(selections, primary).is_ok()
    }

    /// Select every place with the same text, or with the word at the caret.
    pub fn select_all_occurrences(&mut self) -> bool {
        let primary = self.selections().primary();
        let range = if primary.range().is_empty() {
            let Some(word) = word_at(self.text(), primary.head) else {
                return false;
            };
            word
        } else {
            primary.range()
        };
        let matches = literal_ranges(self.text(), &self.text()[range.clone()]);
        let index = matches
            .iter()
            .position(|candidate| *candidate == range)
            .unwrap_or(0);
        let selections = matches.into_iter().map(Selection::from).collect();
        let before = self.selections().clone();
        self.set_selections(selections, index).is_ok() && before != *self.selections()
    }

    /// Move whole lines by one step to the right, or back. What was selected
    /// stays selected.
    pub fn indent_lines(&mut self, indentation: &str, outdent: bool) -> Result<bool, EditError> {
        if indentation.is_empty() || !indentation.chars().all(|c| c == ' ' || c == '\t') {
            return Err(EditError::InvalidIndentation);
        }
        let edits: Vec<_> = self
            .touched_lines()
            .into_iter()
            .map(|start| {
                let removal = if outdent {
                    if self.text()[start..].starts_with('\t') {
                        1
                    } else {
                        self.text()[start..]
                            .bytes()
                            .take(indentation.len())
                            .take_while(|byte| *byte == b' ')
                            .count()
                    }
                } else {
                    0
                };
                (
                    start..start + removal,
                    if outdent { "" } else { indentation },
                )
            })
            .collect();
        let mut text = String::new();
        let mut previous = 0;
        for (range, inserted) in &edits {
            text.push_str(&self.text()[previous..range.start]);
            text.push_str(inserted);
            previous = range.end;
        }
        text.push_str(&self.text()[previous..]);
        let selections = self
            .selections()
            .all()
            .iter()
            .map(|selected| Selection {
                anchor: remap(selected.anchor, &edits),
                head: remap(selected.head, &edits),
            })
            .collect();
        let selections =
            SelectionSet::beside(&text, selections, self.selections().primary_index())?;
        Ok(self.commit_snapshot(text, selections))
    }
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    if left.is_empty() {
        right.start <= left.start && left.start <= right.end
    } else {
        left.start < right.end && right.start < left.end
    }
}

fn word_at(text: &str, caret: usize) -> Option<Range<usize>> {
    let word = |grapheme: &str| {
        grapheme
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    };
    let start = text[..caret]
        .grapheme_indices(true)
        .rev()
        .take_while(|(_, grapheme)| word(grapheme))
        .last()
        .map_or(caret, |(i, _)| i);
    let end = caret
        + text[caret..]
            .graphemes(true)
            .take_while(|grapheme| word(grapheme))
            .map(str::len)
            .sum::<usize>();
    (start < end && is_boundary(text, start) && is_boundary(text, end)).then_some(start..end)
}

fn literal_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    text.match_indices(query)
        .map(|(start, _)| start..start + query.len())
        .filter(|range| is_boundary(text, range.start) && is_boundary(text, range.end))
        .collect()
}

fn remap(byte: usize, edits: &[(Range<usize>, &str)]) -> usize {
    let mut removed = 0;
    let mut inserted = 0;
    for (range, text) in edits {
        if byte < range.start {
            break;
        }
        if byte <= range.end {
            return range.start - removed + inserted + text.len();
        }
        removed += range.len();
        inserted += text.len();
    }
    byte - removed + inserted
}
