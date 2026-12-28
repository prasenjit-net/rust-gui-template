//! Which lines are folded away. Only the view changes, never the text, and a
//! caret is never left in a line that cannot be seen.
use crate::text::{Buffer, Fold, Selection, find_folds, line_starts, syntax::Language};
use std::{collections::BTreeMap, ops::Range};

#[derive(Default)]
pub(crate) struct Folds {
    found_in: Option<(u64, u64, Language)>,
    found: Vec<Fold>,
    /// The first line of what is folded, by its number from zero and its text,
    /// by which it is found again after lines were added above.
    folded: BTreeMap<usize, String>,
    /// The first line, and what is hidden: from its end to that of the last one.
    hidden: Vec<(usize, Range<usize>)>,
}

impl Folds {
    /// Call before the ranges are used: they only fit the text they come from.
    pub(crate) fn update(&mut self, buffer: &Buffer, language: Language) {
        let key = Some((buffer.identity(), buffer.revision(), language));
        if self.found_in == key {
            return;
        }
        self.found_in = key;
        self.found = find_folds(buffer.text(), language);
        if !self.folded.is_empty() {
            let lines: Vec<_> = buffer.text().lines().map(str::trim).collect();
            let mut moved = BTreeMap::new();
            for (old, text) in std::mem::take(&mut self.folded) {
                let headers = self.found.iter().map(|fold| fold.header);
                let same = headers.filter(|header| {
                    lines.get(*header) == Some(&text.as_str()) && !moved.contains_key(header)
                });
                if let Some(new) = same.min_by_key(|header| header.abs_diff(old)) {
                    moved.insert(new, text);
                }
            }
            self.folded = moved;
        }
        self.hide(buffer.text());
    }

    fn hide(&mut self, text: &str) {
        self.hidden.clear();
        if self.folded.is_empty() {
            return;
        }
        let starts = line_starts(text);
        for fold in &self.found {
            // One inside of another is hidden with it.
            let nested = self
                .hidden
                .last()
                .is_some_and(|(_, hidden)| starts[fold.header] < hidden.end);
            if self.folded.contains_key(&fold.header) && !nested {
                self.hidden.push((fold.header, lines(text, &starts, *fold)));
            }
        }
    }

    pub(crate) fn hidden(&self) -> Vec<Range<usize>> {
        self.hidden.iter().map(|(_, range)| range.clone()).collect()
    }

    pub(crate) fn begins_at(&self, line: usize) -> bool {
        let found = self.found.binary_search_by_key(&line, |fold| fold.header);
        found.is_ok()
    }

    pub(crate) fn is_folded(&self, line: usize) -> bool {
        self.folded.contains_key(&line)
    }

    /// Open what hides one of these places.
    pub(crate) fn reveal(&mut self, text: &str, places: impl IntoIterator<Item = usize>) {
        for byte in places {
            let inside = |range: &Range<usize>| range.start < byte && byte <= range.end;
            while let Some((header, _)) = self.hidden.iter().find(|(_, range)| inside(range)) {
                self.folded.remove(header);
                self.hide(text);
            }
        }
    }

    pub(crate) fn toggle(&mut self, line: usize, buffer: &mut Buffer) {
        if self.folded.remove(&line).is_none() {
            let Ok(index) = self.found.binary_search_by_key(&line, |fold| fold.header) else {
                return;
            };
            let text = buffer.text();
            let hidden = lines(text, &line_starts(text), self.found[index]);
            let header = text.lines().nth(line).unwrap_or_default().trim().to_owned();
            // Carets in there move to the end of the line that stays.
            let out = |byte: usize| hidden.start < byte && byte <= hidden.end;
            let selections = buffer.selections().all().iter().map(|selection| {
                if out(selection.anchor) || out(selection.head) {
                    Selection::caret(hidden.start)
                } else {
                    *selection
                }
            });
            let selections: Vec<_> = selections.collect();
            if selections != buffer.selections().all() {
                let primary = buffer.selections().primary_index();
                buffer
                    .set_selections(selections, primary)
                    .expect("lines end between characters");
            }
            self.folded.insert(line, header);
        }
        self.hide(buffer.text());
    }
}

/// From the end of the first line to the end of the last, without its break.
fn lines(text: &str, starts: &[usize], fold: Fold) -> Range<usize> {
    let end = |line: usize| crate::text::line_end(text, starts[line]);
    end(fold.header)..end(fold.end)
}
