//! Where every character is on screen, and which one is at a place. Painting,
//! clicks, carets and folds all ask here, so they can never disagree.
use crate::{
    Options, SyntaxColors,
    text::{snap_back, snap_forward, syntax},
};
use egui::{Color32, Galley, Pos2, Rect, Ui, pos2, text::CharIndex, vec2};
use std::{ops::Range, sync::Arc};

/// So far above and below the text, a click still counts for the nearest row.
const BEYOND: f32 = 5.0;

/// A row on screen shows one line; lines are never wrapped.
struct Row {
    /// The number of the line, from one.
    line: usize,
    /// Where it begins in what is shown.
    byte: usize,
    character: usize,
}

/// What is shown of a text: with line breaks in one form, without folded lines,
/// and with what an input method is composing. Rebuilt only after a change.
pub(crate) struct Projection {
    job: egui::text::LayoutJob,
    /// Where each shown character begins in the text, then the end.
    source: Vec<usize>,
    /// The same places in what is shown.
    shown: Vec<usize>,
    spans: Vec<syntax::Span>,
    preedit: Option<Preedit>,
    rows: Vec<Row>,
    lines: usize,
}

/// Stands in for `replaced` for as long as it is composed.
#[derive(Clone, PartialEq)]
pub(crate) struct Preedit {
    pub(crate) replaced: Range<usize>,
    pub(crate) text: String,
}

impl Projection {
    /// `hidden` are the ranges of folded lines, in order.
    pub(crate) fn new(
        text: &str,
        mut hidden: Vec<Range<usize>>,
        preedit: Option<Preedit>,
        options: &Options,
        color: Color32,
    ) -> Self {
        let composed = preedit.as_ref().map(|preedit| {
            let Range { start, end } = preedit.replaced;
            // Folds behind it move along; one in the replaced text is gone.
            hidden.retain(|fold| fold.end <= start || fold.start >= end);
            for fold in hidden.iter_mut().filter(|fold| fold.start >= end) {
                *fold = fold.start - end + start..fold.end - end + start;
                fold.start += preedit.text.len();
                fold.end += preedit.text.len();
            }
            [&text[..start], &preedit.text, &text[end..]].concat()
        });
        let text = composed.as_deref().unwrap_or(text);
        let mut visible = String::with_capacity(text.len());
        let mut source = Vec::with_capacity(text.len() + 1);
        let mut shown = Vec::with_capacity(text.len() + 1);
        let mut hidden = hidden.into_iter().peekable();
        let mut byte = 0;
        loop {
            // The end of the line above a fold counts as the place of the fold.
            source.push(byte);
            shown.push(visible.len());
            if let Some(fold) = hidden.next_if(|fold| fold.start == byte) {
                byte = fold.end;
            }
            let Some(letter) = text[byte..].chars().next() else {
                break;
            };
            if text[byte..].starts_with("\r\n") {
                visible.push('\n');
                byte += 2;
            } else {
                visible.push(letter);
                byte += letter.len_utf8();
            }
        }

        let starts = crate::text::line_starts(text);
        let mut rows = Vec::new();
        let (mut byte, mut character) = (0, 0);
        for row in visible.split('\n') {
            rows.push(Row {
                line: starts.partition_point(|start| *start <= source[character]),
                byte,
                character,
            });
            byte += row.len() + 1;
            character += row.chars().count() + 1;
        }
        let spans = syntax::highlight(&visible, options.language);
        Self {
            job: layout_job(visible, &spans, options, color),
            source,
            shown,
            spans,
            preedit,
            rows,
            lines: starts.len(),
        }
    }

    /// How many lines the text has, with those that are folded away.
    pub(crate) fn line_count(&self) -> usize {
        self.lines
    }
}

fn layout_job(
    text: String,
    spans: &[syntax::Span],
    options: &Options,
    color: Color32,
) -> egui::text::LayoutJob {
    let format = |color| egui::TextFormat {
        line_height: Some(options.line_height),
        ..egui::TextFormat::simple(options.font.clone(), color)
    };
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let mut end = 0;
    if let Some(colors) = &options.syntax {
        for span in spans {
            if end < span.range.start {
                job.append(&text[end..span.range.start], 0.0, format(color));
            }
            let part = &text[span.range.clone()];
            job.append(part, 0.0, format(colors.of(span.kind)));
            end = span.range.end;
        }
    }
    if end < text.len() || text.is_empty() {
        job.append(&text[end..], 0.0, format(color));
    }
    job
}

impl SyntaxColors {
    fn of(&self, kind: syntax::Kind) -> Color32 {
        match kind {
            syntax::Kind::Comment => self.comment,
            syntax::Kind::String => self.string,
            syntax::Kind::Number => self.number,
            syntax::Kind::Keyword => self.keyword,
            syntax::Kind::Type => self.type_name,
            syntax::Kind::Function => self.function,
            syntax::Kind::Property => self.property,
            syntax::Kind::Tag => self.tag,
        }
    }
}

/// A text as it is laid out in one frame. Offsets are bytes in the text, on the
/// boundaries of characters.
#[derive(Clone)]
pub struct Geometry {
    projection: Arc<Projection>,
    galley: Arc<Galley>,
    /// Where the first character is, which can be out of view.
    pub origin: Pos2,
}

impl Geometry {
    pub(crate) fn new(ui: &Ui, projection: Arc<Projection>, origin: Pos2) -> Self {
        // egui keeps the galley from the last frame, and knows when it is no
        // longer valid, such as after a change of fonts.
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(projection.job.clone()));
        Self {
            projection,
            galley,
            origin,
        }
    }

    pub(crate) fn galley(&self) -> &Arc<Galley> {
        &self.galley
    }

    pub(crate) fn visible_text(&self) -> &str {
        &self.projection.job.text
    }

    pub(crate) fn size(&self) -> egui::Vec2 {
        self.galley.size()
    }

    // ----- Characters -----

    /// The index of the character at `byte`. For one in a fold, that is the end
    /// of the line above it.
    fn character_at(&self, byte: usize) -> usize {
        self.character_at_composed(match &self.projection.preedit {
            Some(Preedit { replaced, text }) if byte > replaced.start => {
                if byte < replaced.end {
                    replaced.start
                } else {
                    byte - replaced.len() + text.len()
                }
            }
            _ => byte,
        })
    }

    /// The same, with `byte` counting what is being composed.
    fn character_at_composed(&self, byte: usize) -> usize {
        let source = &self.projection.source;
        source.partition_point(|place| *place <= byte) - 1
    }

    /// Where a shown character is in the text; None inside of what is composed.
    pub(crate) fn byte_of(&self, character: usize) -> Option<usize> {
        let source = &self.projection.source;
        let byte = source[character.min(source.len() - 1)];
        match &self.projection.preedit {
            Some(Preedit { replaced, text }) if byte > replaced.start => {
                if byte < replaced.start + text.len() {
                    None
                } else {
                    Some(byte - text.len() + replaced.len())
                }
            }
            _ => Some(byte),
        }
    }

    pub(crate) fn cursor(&self, byte: usize) -> egui::text::CCursor {
        egui::text::CCursor::new(self.character_at(byte))
    }

    fn row_of_character(&self, character: usize) -> usize {
        let rows = &self.projection.rows;
        rows.partition_point(|row| row.character <= character) - 1
    }

    fn character_rect(&self, character: usize) -> Rect {
        let row = self.row_of_character(character);
        let rect = self.row(row);
        let x = rect.left() + self.row_offset(row, character);
        Rect::from_x_y_ranges(x..=x, rect.y_range())
    }

    /// How many characters a row shows. egui can have more glyphs than that: it
    /// puts an accent without a letter onto a circle of its own.
    fn row_length(&self, row: usize) -> usize {
        let rows = &self.projection.rows;
        let next = rows.get(row + 1).map(|next| next.character);
        next.unwrap_or(self.projection.shown.len()) - 1 - rows[row].character
    }

    fn row_offset(&self, row: usize, character: usize) -> f32 {
        let column = character - self.projection.rows[row].character;
        let placed = &self.galley.rows[row];
        if column < self.row_length(row) {
            placed.x_offset(CharIndex(column))
        } else {
            placed.size.x
        }
    }

    /// The caret before the character at `byte`: a rectangle without width.
    pub fn caret(&self, byte: usize) -> Rect {
        self.character_rect(self.character_at(byte))
    }

    /// The nearest place for a caret.
    pub fn byte_at(&self, pointer: Pos2) -> usize {
        let rows = &self.projection.rows;
        let last = rows.len() - 1;
        let row = self.row_at(pointer.y);
        let x = pointer.x - self.origin.x;
        let column = if pointer.y < self.row(0).top() - BEYOND {
            0
        } else if pointer.y > self.row(last).bottom() + BEYOND {
            self.row_length(last)
        } else {
            let column = self.galley.rows[row].char_at(x).0;
            column.min(self.row_length(row))
        };
        // That can be between a letter and its accent; then take the nearer side.
        let shown = &self.projection.shown;
        let place = shown[rows[row].character + column];
        let index = |place: usize| shown.partition_point(|byte| *byte < place);
        let before = index(snap_back(self.visible_text(), place));
        let after = index(snap_forward(self.visible_text(), place));
        let distance = |character| (self.row_offset(row, character) - x).abs();
        let character = if before == after || distance(before) <= distance(after) {
            before
        } else {
            after
        };
        self.byte_of(character).unwrap_or_else(|| {
            let preedit = self.projection.preedit.as_ref();
            preedit.map_or(0, |preedit| preedit.replaced.end)
        })
    }

    /// Whether this is code, rather than a comment or a string.
    pub(crate) fn is_code(&self, byte: usize) -> bool {
        let shown = self.projection.shown[self.character_at(byte)];
        let spans = &self.projection.spans;
        let index = spans.partition_point(|span| span.range.end <= shown);
        !spans.get(index).is_some_and(|span| {
            let text = matches!(span.kind, syntax::Kind::Comment | syntax::Kind::String);
            text && span.range.contains(&shown)
        })
    }

    /// Where the composed text begins, and the caret behind it.
    pub(crate) fn preedit(&self) -> Option<(Rect, Rect)> {
        let Preedit { replaced, text } = self.projection.preedit.as_ref()?;
        let place = |byte| self.character_rect(self.character_at_composed(byte));
        Some((place(replaced.start), place(replaced.start + text.len())))
    }

    // ----- Rows -----

    pub fn row_count(&self) -> usize {
        self.projection.rows.len()
    }

    /// The number of the line in this row, from one.
    pub(crate) fn line_of_row(&self, row: usize) -> usize {
        self.projection.rows[row].line
    }

    pub(crate) fn row_text(&self, row: usize) -> &str {
        let rows = &self.projection.rows;
        let text = self.visible_text();
        let end = rows.get(row + 1).map_or(text.len(), |next| next.byte - 1);
        &text[rows[row].byte..end]
    }

    /// How far to the right the text is after some characters of a row.
    pub(crate) fn row_width(&self, row: usize, characters: usize) -> f32 {
        self.row_offset(row, self.projection.rows[row].character + characters)
    }

    pub fn row(&self, row: usize) -> Rect {
        let row = &self.galley.rows[row];
        Rect::from_min_max(
            self.origin + vec2(0.0, row.min_y()),
            self.origin + vec2(row.size.x, row.max_y()),
        )
    }

    /// The rows that are at least partly within these heights.
    pub(crate) fn rows_in(&self, clip: Rect) -> Range<usize> {
        let rows = &self.galley.rows;
        let (top, bottom) = (clip.top() - self.origin.y, clip.bottom() - self.origin.y);
        let first = rows.partition_point(|row| row.max_y() <= top);
        let end = rows.partition_point(|row| row.min_y() < bottom);
        first..end.max(first)
    }

    /// The row at this height, or the nearest one.
    pub(crate) fn row_at(&self, y: f32) -> usize {
        let rows = &self.galley.rows;
        let row = rows.partition_point(|row| row.max_y() <= y - self.origin.y);
        row.min(rows.len() - 1)
    }

    pub(crate) fn row_of(&self, byte: usize) -> usize {
        self.row_of_character(self.character_at(byte))
    }

    /// What a range covers in each row within the clip. A selected line break
    /// shows as a little space, so that empty lines can be seen to be selected.
    pub fn ranges(&self, range: Range<usize>, clip: Rect) -> Vec<Rect> {
        let start = self.character_at(range.start);
        let end = self.character_at(range.end);
        if start >= end {
            return Vec::new();
        }
        let visible = self.rows_in(clip);
        let first = self.row_of_character(start).max(visible.start);
        let last = (self.row_of_character(end) + 1).min(visible.end);
        (first..last)
            .filter_map(|row| {
                let begin = self.projection.rows[row].character;
                let count = self.row_length(row);
                let rect = self.row(row);
                let left = start.max(begin);
                let right = end.min(begin + count);
                let break_width = if end > begin + count { 5.0 } else { 0.0 };
                (left <= right && (left < right || break_width > 0.0)).then(|| {
                    let x = |character| rect.left() + self.row_offset(row, character);
                    Rect::from_min_max(
                        pos2(x(left), rect.top()),
                        pos2(x(right) + break_width, rect.bottom()),
                    )
                })
            })
            .collect()
    }
}
