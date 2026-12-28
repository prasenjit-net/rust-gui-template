//! Which lines can be folded away. This only finds them; the widget hides them.
use super::syntax::{self, Kind, Language};

/// Lines counted from zero. The first one stays visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fold {
    pub header: usize,
    pub end: usize,
}

pub fn find_folds(text: &str, language: Language) -> Vec<Fold> {
    let mut folds = match language {
        Language::Python | Language::Yaml => indentation_folds(text),
        Language::Plain => Vec::new(),
        _ => bracket_folds(text, language),
    };
    // One for each line: the largest that begins there.
    folds.sort_unstable_by_key(|fold| (fold.header, std::cmp::Reverse(fold.end)));
    folds.dedup_by_key(|fold| fold.header);
    folds
}

fn bracket_folds(text: &str, language: Language) -> Vec<Fold> {
    let spans = syntax::highlight(text, language);
    let mut span_index = 0;
    let mut line = 0;
    let mut stack = Vec::new();
    let mut folds = Vec::new();
    for (byte, ch) in text.char_indices() {
        while spans
            .get(span_index)
            .is_some_and(|span| span.range.end <= byte)
        {
            span_index += 1;
        }
        let ignored = spans.get(span_index).is_some_and(|span| {
            span.range.contains(&byte) && matches!(span.kind, Kind::String | Kind::Comment)
        });
        if !ignored {
            match ch {
                '{' => stack.push(('{', line)),
                '[' => stack.push(('[', line)),
                '}' | ']' => {
                    let open = if ch == '}' { '{' } else { '[' };
                    if stack.last().is_some_and(|(kind, _)| *kind == open)
                        && let Some((_, header)) = stack.pop()
                        && line > header + 1
                    {
                        // The line that closes it stays, as in `} else {`.
                        let end = line - 1;
                        folds.push(Fold { header, end });
                    }
                }
                _ => {}
            }
        }
        if ch == '\n' {
            line += 1;
        }
    }
    folds
}

fn indentation_folds(text: &str) -> Vec<Fold> {
    let mut folds = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut previous = None;
    for (line, content) in text.lines().enumerate() {
        if content.trim().is_empty() {
            continue;
        }
        let width = content
            .chars()
            .take_while(|ch| matches!(ch, ' ' | '\t'))
            .map(|ch| if ch == '\t' { 4 } else { 1 })
            .sum::<usize>();
        if let Some((previous_line, previous_width)) = previous {
            while let Some((header, _)) = stack.pop_if(|(_, header_width)| width <= *header_width) {
                if previous_line > header {
                    folds.push(Fold {
                        header,
                        end: previous_line,
                    });
                }
            }
            if width > previous_width {
                stack.push((previous_line, previous_width));
            }
        }
        previous = Some((line, width));
    }
    if let Some((last_line, _)) = previous {
        for (header, _) in stack {
            if last_line > header {
                folds.push(Fold {
                    header,
                    end: last_line,
                });
            }
        }
    }
    folds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braces_ignore_comment_and_string_tokens_and_keep_nested_lines() {
        let text = "fn main() {\r\n  let x = \"{ }\"; // {\r\n  if x {\r\n    run();\r\n  }\r\n}";
        assert_eq!(
            find_folds(text, Language::Rust),
            [Fold { header: 0, end: 4 }, Fold { header: 2, end: 3 }]
        );
    }

    #[test]
    fn indentation_folds_skip_blank_lines_and_close_at_dedent() {
        let text = "def one():\n  if x:\n    pass\n\n  done()\nnext()\n";
        assert_eq!(
            find_folds(text, Language::Python),
            [Fold { header: 0, end: 4 }, Fold { header: 1, end: 2 }]
        );
    }

    #[test]
    fn plain_text_has_no_implicit_folds() {
        assert!(find_folds("a {\n b\n}", Language::Plain).is_empty());
    }
}
