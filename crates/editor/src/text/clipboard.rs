//! Copying and pasting with several carets, and of whole lines.
use super::{Buffer, EditError, Selection, line_start};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

/// What was copied, in the order of the text. The system's clipboard only holds
/// the plain text; with this, every caret gets its own piece back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clipboard {
    fragments: Vec<String>,
    text: String,
    lines: bool,
}

impl Clipboard {
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The line around a caret, always with an end, and what cutting it removes.
/// The last line has no end of its own, so the one before it goes instead.
fn line_at(text: &str, caret: usize) -> (String, Range<usize>) {
    let start = line_start(text, caret);
    if let Some(length) = text[start..].find('\n') {
        let range = start..start + length + 1;
        return (text[range.clone()].to_owned(), range);
    }
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let before = text[..start]
        .strip_suffix("\r\n")
        .or_else(|| text[..start].strip_suffix('\n'))
        .unwrap_or(&text[..start]);
    let line = format!("{}{newline}", &text[start..]);
    (line, before.len()..text.len())
}

impl Buffer {
    fn only_carets(&self) -> bool {
        let mut selections = self.selections().all().iter();
        selections.all(|selection| selection.range().is_empty())
    }

    /// The selected text, or without any, the lines that the carets are in.
    pub fn copy(&self) -> Clipboard {
        let selections = self.selections().all().iter();
        if self.only_carets() {
            let mut seen = BTreeSet::new();
            let fragments: Vec<_> = selections
                .map(|selection| line_at(self.text(), selection.head))
                .filter_map(|(line, removed)| seen.insert(removed.start).then_some(line))
                .collect();
            return Clipboard {
                text: fragments.concat(),
                fragments,
                lines: true,
            };
        }
        let fragments: Vec<_> = selections
            .map(|selection| self.text()[selection.range()].to_owned())
            .collect();
        Clipboard {
            text: fragments.join("\n"),
            fragments,
            lines: false,
        }
    }

    pub fn cut(&mut self) -> Result<Clipboard, EditError> {
        let clipboard = self.copy();
        if clipboard.lines {
            let selections = self.selections().all().iter();
            let lines = selections
                .map(|selection| line_at(self.text(), selection.head).1.into())
                .collect();
            self.replace_ranges(lines, self.selections().primary_index(), &[""])?;
        } else {
            self.replace_selections(&[""])?;
        }
        Ok(clipboard)
    }

    /// `copied` is what this app copied last, if anything.
    pub fn paste(&mut self, text: &str, copied: Option<&Clipboard>) -> Result<bool, EditError> {
        if text.is_empty() {
            return Ok(false);
        }
        let copied = copied.filter(|copied| copied.text == text);
        if let Some(copied) = copied
            && copied.lines
            && self.only_carets()
        {
            return self.paste_lines(copied);
        }
        let count = self.selections().all().len();
        if let Some(copied) = copied
            && copied.fragments.len() == count
        {
            let fragments: Vec<_> = copied.fragments.iter().map(String::as_str).collect();
            return self.replace_selections(&fragments);
        }
        // Text from elsewhere is shared out if it has a line for every caret.
        let rows: Vec<_> = text
            .split('\n')
            .map(|row| row.strip_suffix('\r').unwrap_or(row))
            .collect();
        if count > 1 && rows.len() == count {
            self.replace_selections(&rows)
        } else {
            self.replace_selections(&[text])
        }
    }

    /// Whole lines go above the line of the caret, which stays where it was.
    fn paste_lines(&mut self, copied: &Clipboard) -> Result<bool, EditError> {
        let before = self.selections().clone();
        let own = copied.fragments.len() == before.all().len();
        let mut inserted = BTreeMap::new();
        for (index, selection) in before.all().iter().enumerate() {
            let fragment = if own {
                &copied.fragments[index]
            } else {
                &copied.text
            };
            let start = line_start(self.text(), selection.head);
            inserted.entry(start).or_insert(fragment.as_str());
        }
        let carets = before.all().iter().map(|selection| {
            let above = inserted.range(..=selection.head);
            let added: usize = above.map(|(_, fragment)| fragment.len()).sum();
            Selection::caret(selection.head + added)
        });
        let carets = carets.collect();
        let places = inserted.keys().map(|start| Selection::caret(*start));
        let fragments: Vec<_> = inserted.values().copied().collect();
        let changed = self.replace_ranges(places.collect(), 0, &fragments)?;
        if changed {
            self.set_selections_beside(carets, before.primary_index())?;
        }
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_copied_with_an_end_and_cut_without_a_trace() {
        for (text, caret, line, removed) in [
            ("", 0, "\n", 0..0),
            ("solo", 2, "solo\n", 0..4),
            ("a\n\nb", 2, "\n", 2..3),
            ("a\n", 2, "\n", 1..2),
            ("a\r\n", 3, "\r\n", 1..3),
            ("é 🌍\r\nlast", 2, "é 🌍\r\n", 0..9),
            ("é 🌍\r\nlast", 11, "last\r\n", 7..13),
        ] {
            assert_eq!(line_at(text, caret), (line.to_owned(), removed), "{text:?}");
        }
    }
}
