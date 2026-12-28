//! Finding and replacing a text as it is written, without patterns.
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    pub match_case: bool,
    pub whole_word: bool,
}

/// Where `query` is in the text; the places never overlap.
pub fn find_matches(text: &str, query: &str, options: SearchOptions) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    let in_word = |letter: char| letter.is_alphanumeric() || letter == '_';
    let wanted = |range: &Range<usize>| {
        let before = text[..range.start].chars().next_back();
        let after = text[range.end..].chars().next();
        !options.whole_word || !(before.is_some_and(in_word) || after.is_some_and(in_word))
    };
    if options.match_case {
        let found = text.match_indices(query);
        let ranges = found.map(|(start, found)| start..start + found.len());
        return ranges.filter(wanted).collect();
    }
    // A letter can become longer in lower case, like İ. With the places of all
    // letters in both texts, a match never begins or ends inside of one.
    let mut lower = String::with_capacity(text.len());
    let mut places = Vec::with_capacity(text.len() + 1);
    for (original, letter) in text.char_indices() {
        places.push((lower.len(), original));
        lower.extend(letter.to_lowercase());
    }
    places.push((lower.len(), text.len()));
    let original = |lower: usize| {
        let index = places.binary_search_by_key(&lower, |place| place.0);
        index.ok().map(|index| places[index].1)
    };
    lower
        .match_indices(&query.to_lowercase())
        .filter_map(|(start, found)| Some(original(start)?..original(start + found.len())?))
        .filter(wanted)
        .collect()
}

/// The text with something else in all of these places, which must be in order.
pub fn replace_matches(text: &str, places: &[Range<usize>], replacement: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut end = 0;
    for place in places {
        result.push_str(&text[end..place.start]);
        result.push_str(replacement);
        end = place.end;
    }
    result.push_str(&text[end..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_that_change_their_length_keep_their_places() {
        let options = SearchOptions::default();
        assert_eq!(find_matches("É é 🌍", "é", options), [0..2, 3..5]);
        assert_eq!(find_matches("İ", "i", options), []);
        assert_eq!(find_matches("xİİ", "i\u{307}", options), [1..3, 3..5]);
    }

    #[test]
    fn options_narrow_the_search() {
        let any = SearchOptions::default();
        assert_eq!(find_matches("text", "", any), []);
        assert_eq!(find_matches("aaaa", "aa", any), [0..2, 2..4]);
        let exact = SearchOptions {
            match_case: true,
            whole_word: true,
        };
        let found = find_matches("cat Cat cat_cat cat!", "cat", exact);
        assert_eq!(found, [0..3, 16..19]);
    }

    #[test]
    fn replacing_everything_does_not_search_what_it_put_in() {
        assert_eq!(replace_matches("é é", &[0..2, 3..5], "éé"), "éé éé");
        assert_eq!(replace_matches("a\r\na", &[0..1, 3..4], "b"), "b\r\nb");
        assert_eq!(replace_matches("abc", &[], "x"), "abc");
    }
}
