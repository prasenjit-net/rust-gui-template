//! Moving and deleting by whole words.
use super::{Buffer, Direction, EditError, Selection};
use unicode_segmentation::UnicodeSegmentation;

impl Buffer {
    pub fn move_word(&mut self, direction: Direction, extend: bool) {
        let selections = self
            .selections()
            .all()
            .iter()
            .map(|selection| {
                let head = word_neighbor(self.text(), selection.head, direction);
                let anchor = if extend { selection.anchor } else { head };
                Selection { anchor, head }
            })
            .collect();
        self.set_selections(selections, self.selections().primary_index())
            .expect("words begin and end between characters");
    }

    pub fn delete_word(&mut self, direction: Direction) -> Result<bool, EditError> {
        let selections = self
            .selections()
            .all()
            .iter()
            .map(|selection| {
                if selection.range().is_empty() {
                    Selection {
                        anchor: selection.anchor,
                        head: word_neighbor(self.text(), selection.head, direction),
                    }
                } else {
                    *selection
                }
            })
            .collect();
        self.replace_ranges(selections, self.selections().primary_index(), &[""])
    }
}

/// The end of the next word, with the space behind it, or the start of the one
/// before. Looks no further than needed.
fn word_neighbor(text: &str, byte: usize, direction: Direction) -> usize {
    #[derive(Clone, Copy, PartialEq)]
    enum Class {
        Space,
        Word,
        Sign,
    }
    let class = |grapheme: &str| match grapheme.chars().next() {
        Some(letter) if letter.is_whitespace() => Class::Space,
        Some(letter) if letter.is_alphanumeric() || letter == '_' => Class::Word,
        _ => Class::Sign,
    };
    match direction {
        Direction::Forward => {
            let mut graphemes = text[byte..].graphemes(true).peekable();
            let first = graphemes.peek().map(|grapheme| class(grapheme));
            let mut end = byte;
            while let Some(next) = graphemes.next_if(|next| Some(class(next)) == first) {
                end += next.len();
            }
            while let Some(next) = graphemes.next_if(|next| class(next) == Class::Space) {
                end += next.len();
            }
            end
        }
        Direction::Backward => {
            let mut graphemes = text[..byte].graphemes(true).rev().peekable();
            let mut start = byte;
            while let Some(next) = graphemes.next_if(|next| class(next) == Class::Space) {
                start -= next.len();
            }
            let first = graphemes.peek().map(|grapheme| class(grapheme));
            while let Some(next) = graphemes.next_if(|next| Some(class(next)) == first) {
                start -= next.len();
            }
            start
        }
    }
}
