//! The text being edited, with its carets and its history. Nothing in here knows
//! about windows, so all of it is tested on plain strings.
mod buffer;
mod clipboard;
mod commands;
mod composition;
mod folding;
mod grapheme;
mod indentation;
mod navigation;
mod pairing;
mod search;
mod selection;
pub mod syntax;

pub use buffer::{Buffer, Direction};
pub use clipboard::Clipboard;
pub use composition::Composition;
pub use folding::{Fold, find_folds};
pub use grapheme::snap_back;
pub(crate) use grapheme::snap_forward;
pub use indentation::Indentation;
pub use pairing::matching_brackets;
pub use search::{SearchOptions, find_matches, replace_matches};
pub use selection::{EditError, Selection, SelectionSet};

/// Where the line around `byte` begins.
pub(crate) fn line_start(text: &str, byte: usize) -> usize {
    text[..byte].rfind('\n').map_or(0, |newline| newline + 1)
}

/// Where it ends, before its line break.
pub(crate) fn line_end(text: &str, byte: usize) -> usize {
    let end = text[byte..]
        .find('\n')
        .map_or(text.len(), |length| byte + length);
    if end > byte && text[..end].ends_with('\r') && end < text.len() {
        end - 1
    } else {
        end
    }
}

/// Where every line begins.
pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(byte, _)| byte + 1))
        .collect()
}

/// Line and column of a byte offset, as people count them: from one, and in
/// characters as they see them.
pub fn line_column(text: &str, byte: usize) -> (usize, usize) {
    use unicode_segmentation::UnicodeSegmentation;
    let start = line_start(text, byte);
    let line = text[..start].matches('\n').count() + 1;
    (line, text[start..byte].graphemes(true).count() + 1)
}

#[cfg(test)]
mod tests {
    mod commands;
    mod composition;
    mod editing;
    mod typing;

    #[test]
    fn positions_are_counted_like_people_do() {
        let text = "é\r\ne\u{301}👩‍💻x";
        assert_eq!(super::line_column(text, 0), (1, 1));
        assert_eq!(super::line_column(text, 2), (1, 2));
        assert_eq!(super::line_column(text, text.len()), (2, 4));
        assert_eq!(super::line_end(text, 0), 2);
        assert_eq!(super::line_end(text, 2), 2);
        assert_eq!(super::line_end(text, 4), text.len());
        assert_eq!(super::line_starts("a\nb\n"), [0, 2, 4]);
    }
}
