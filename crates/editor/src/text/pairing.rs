//! Brackets and quotes come in pairs.
use super::{Buffer, Direction, EditError, Selection};
use std::ops::Range;

impl Buffer {
    /// Put a pair around every caret, or around every selection, which stays
    /// selected.
    pub fn insert_pair(&mut self, open: char, close: char) -> Result<bool, EditError> {
        let before = self.text().to_owned();
        let selections = self.selections().clone();
        let mut fragments = Vec::with_capacity(selections.all().len());
        let mut targets = Vec::with_capacity(selections.all().len());
        let mut shift = 0isize;
        for selected in selections.all() {
            let range = selected.range();
            let content = &before[range.clone()];
            // One that is there already can close this pair as well.
            let existing_close = content.is_empty() && before[range.end..].starts_with(close);
            let fragment = if existing_close {
                format!("{open}")
            } else {
                format!("{open}{content}{close}")
            };
            let inner_start = (range.start as isize + shift) as usize + open.len_utf8();
            let inner_end = inner_start + content.len();
            targets.push(Selection {
                anchor: inner_start,
                head: inner_end,
            });
            shift += fragment.len() as isize - content.len() as isize;
            fragments.push(fragment);
        }
        let pieces: Vec<&str> = fragments.iter().map(String::as_str).collect();
        let changed = self.replace_selections(&pieces)?;
        if changed {
            self.set_selections_beside(targets, selections.primary_index())?;
        }
        Ok(changed)
    }

    /// Step over the closing one, if it is what follows every caret.
    pub fn skip_closing(&mut self, close: char) -> bool {
        if self.selections().all().iter().all(|selection| {
            selection.range().is_empty() && self.text()[selection.head..].starts_with(close)
        }) {
            self.move_horizontal(Direction::Forward, false);
            true
        } else {
            false
        }
    }
}

/// The bracket next to the caret and the one that belongs to it. Brackets for
/// which `counts` is false are skipped, such as those in comments.
pub fn matching_brackets(
    text: &str,
    caret: usize,
    counts: impl Fn(usize) -> bool,
) -> Option<(Range<usize>, Range<usize>)> {
    let bracket_at = |byte: usize| {
        let bracket = *text.as_bytes().get(byte)?;
        b"()[]{}".contains(&bracket).then_some((byte, bracket))
    };
    // The one after the caret comes first, even if it does not count.
    let after = bracket_at(caret);
    let (start, bracket) = after
        .or_else(|| bracket_at(caret.checked_sub(1)?))
        .filter(|(byte, _)| counts(*byte))?;
    let (partner, forward) = match bracket {
        b'(' => (b')', true),
        b'[' => (b']', true),
        b'{' => (b'}', true),
        b')' => (b'(', false),
        b']' => (b'[', false),
        _ => (b'{', false),
    };
    let mut depth = 0;
    let mut closes = |byte: usize| {
        let found = text.as_bytes()[byte];
        if (found == bracket || found == partner) && counts(byte) {
            depth += if found == bracket { 1 } else { -1 };
        }
        depth == 0
    };
    let end = if forward {
        (start..text.len()).find(|byte| closes(*byte))
    } else {
        (0..=start).rev().find(|byte| closes(*byte))
    }?;
    Some((start..start + 1, end..end + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_multiselections_and_undo_restores_original_ranges() {
        let mut buffer = Buffer::new("é one two".into());
        buffer
            .set_selections(
                vec![
                    Selection { anchor: 3, head: 6 },
                    Selection {
                        anchor: 7,
                        head: 10,
                    },
                ],
                1,
            )
            .unwrap();
        let original = buffer.selections().clone();
        assert!(buffer.insert_pair('(', ')').unwrap());
        assert_eq!(buffer.text(), "é (one) (two)");
        assert_eq!(
            buffer.selections().all(),
            &[
                Selection { anchor: 4, head: 7 },
                Selection {
                    anchor: 10,
                    head: 13
                }
            ]
        );
        assert!(buffer.undo());
        assert_eq!(buffer.text(), "é one two");
        assert_eq!(buffer.selections(), &original);
    }

    #[test]
    fn paired_caret_and_existing_closer_do_not_duplicate_delimiters() {
        let mut buffer = Buffer::new("x)".into());
        buffer.set_selections(vec![Selection::caret(1)], 0).unwrap();
        buffer.insert_pair('(', ')').unwrap();
        assert_eq!(buffer.text(), "x()");
        assert_eq!(buffer.selections().all(), &[Selection::caret(2)]);
        assert!(buffer.skip_closing(')'));
        assert_eq!(buffer.selections().all(), &[Selection::caret(3)]);
        assert_eq!(buffer.text(), "x()");
        assert!(buffer.undo());
        assert_eq!(buffer.text(), "x)");
    }

    #[test]
    fn matching_is_nested_and_read_only() {
        let any = |_| true;
        let text = "a([x])\r\n";
        assert_eq!(matching_brackets(text, 1, any), Some((1..2, 5..6)));
        assert_eq!(matching_brackets(text, 3, any), Some((2..3, 4..5)));
        assert_eq!(matching_brackets(text, 6, any), Some((5..6, 1..2)));
        assert_eq!(matching_brackets("(unfinished", 1, any), None);
        let text = "(\"ignored )\" + [ok])";
        let excluded = 2..12;
        assert_eq!(
            matching_brackets(text, 0, |byte| !excluded.contains(&byte)),
            Some((0..1, text.len() - 1..text.len()))
        );
    }
}
