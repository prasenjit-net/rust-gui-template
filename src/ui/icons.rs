//! Line icons, drawn on a grid of 16 by 16. To add one, name it in [`Icon`] and
//! give its lines in [`parts`]; the gallery shows all of them.
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Icon {
    Bell,
    Bottom,
    Case,
    Chart,
    Check,
    Chevron,
    Code,
    Columns,
    Copy,
    Cross,
    Dots,
    Down,
    File,
    Folder,
    Gear,
    Info,
    Left,
    Moon,
    Pen,
    Plus,
    Redo,
    Right,
    Rows,
    Save,
    Search,
    Sun,
    Trash,
    Undo,
    Up,
    Warning,
    Word,
}

impl Icon {
    pub(crate) const ALL: [Self; 31] = [
        Self::Bell,
        Self::Bottom,
        Self::Case,
        Self::Chart,
        Self::Check,
        Self::Chevron,
        Self::Code,
        Self::Columns,
        Self::Copy,
        Self::Cross,
        Self::Dots,
        Self::Down,
        Self::File,
        Self::Folder,
        Self::Gear,
        Self::Info,
        Self::Left,
        Self::Moon,
        Self::Pen,
        Self::Plus,
        Self::Redo,
        Self::Right,
        Self::Rows,
        Self::Save,
        Self::Search,
        Self::Sun,
        Self::Trash,
        Self::Undo,
        Self::Up,
        Self::Warning,
        Self::Word,
    ];
}

enum Part {
    Line(&'static [(f32, f32)]),
    Closed(&'static [(f32, f32)]),
    Circle(f32, f32, f32),
    Dot(f32, f32),
}
use Part::{Circle, Closed, Dot, Line};

fn parts(icon: Icon) -> &'static [Part] {
    match icon {
        Icon::Bell => &[
            Closed(&[
                (3.0, 11.5),
                (4.2, 9.8),
                (4.2, 6.8),
                (5.2, 4.2),
                (8.0, 2.8),
                (10.8, 4.2),
                (11.8, 6.8),
                (11.8, 9.8),
                (13.0, 11.5),
            ]),
            Line(&[(6.6, 13.4), (9.4, 13.4)]),
        ],
        Icon::Bottom => &[FRAME, Line(&[(2.0, 9.5), (14.0, 9.5)])],
        Icon::Case => &[
            Line(&[(1.5, 12.5), (5.0, 3.5), (8.5, 12.5)]),
            Line(&[(2.9, 9.3), (7.1, 9.3)]),
            Circle(12.0, 10.1, 2.2),
            Line(&[(14.4, 7.4), (14.4, 12.6)]),
        ],
        Icon::Chart => &[
            Line(&[(2.5, 2.5), (2.5, 13.5), (13.5, 13.5)]),
            Line(&[(5.0, 10.0), (7.5, 6.8), (9.8, 8.6), (13.0, 4.0)]),
        ],
        Icon::Check => &[Line(&[(3.0, 8.5), (6.2, 11.5), (13.0, 4.5)])],
        Icon::Chevron => &[Line(&[(6.0, 4.0), (10.0, 8.0), (6.0, 12.0)])],
        Icon::Code => &[
            Line(&[(5.0, 4.0), (1.5, 8.0), (5.0, 12.0)]),
            Line(&[(11.0, 4.0), (14.5, 8.0), (11.0, 12.0)]),
            Line(&[(9.2, 3.0), (6.8, 13.0)]),
        ],
        Icon::Columns => &[FRAME, Line(&[(8.0, 3.0), (8.0, 13.0)])],
        Icon::Copy => &[
            Closed(&[(5.5, 5.5), (13.5, 5.5), (13.5, 13.5), (5.5, 13.5)]),
            Line(&[
                (10.5, 5.5),
                (10.5, 2.5),
                (2.5, 2.5),
                (2.5, 10.5),
                (5.5, 10.5),
            ]),
        ],
        Icon::Cross => &[
            Line(&[(4.0, 4.0), (12.0, 12.0)]),
            Line(&[(12.0, 4.0), (4.0, 12.0)]),
        ],
        Icon::Dots => &[Dot(3.5, 8.0), Dot(8.0, 8.0), Dot(12.5, 8.0)],
        Icon::Down => &[Line(&[(4.0, 6.0), (8.0, 10.0), (12.0, 6.0)])],
        Icon::File => &[
            Closed(&[
                (3.5, 2.0),
                (9.0, 2.0),
                (12.5, 5.5),
                (12.5, 14.0),
                (3.5, 14.0),
            ]),
            Line(&[(9.0, 2.0), (9.0, 5.5), (12.5, 5.5)]),
        ],
        Icon::Folder => &[Closed(&[
            (2.0, 4.5),
            (6.0, 4.5),
            (7.5, 6.0),
            (14.0, 6.0),
            (14.0, 13.0),
            (2.0, 13.0),
        ])],
        Icon::Gear => &[
            Line(&[(3.0, 4.5), (8.0, 4.5)]),
            Line(&[(11.0, 4.5), (13.0, 4.5)]),
            Line(&[(3.0, 11.5), (5.0, 11.5)]),
            Line(&[(8.0, 11.5), (13.0, 11.5)]),
            Line(&[(9.5, 3.0), (9.5, 6.0)]),
            Line(&[(6.5, 10.0), (6.5, 13.0)]),
        ],
        Icon::Info => &[
            Circle(8.0, 8.0, 6.0),
            Line(&[(8.0, 7.4), (8.0, 11.0)]),
            Dot(8.0, 5.1),
        ],
        Icon::Left => &[FRAME, Line(&[(6.0, 3.0), (6.0, 13.0)])],
        Icon::Moon => &[Closed(&[
            (13.5, 9.5),
            (12.6, 11.6),
            (10.9, 13.2),
            (8.6, 14.0),
            (6.2, 13.7),
            (4.1, 12.5),
            (2.7, 10.6),
            (2.2, 8.2),
            (2.8, 5.8),
            (4.3, 3.8),
            (6.5, 2.5),
            (6.1, 4.8),
            (6.7, 7.1),
            (8.3, 8.9),
            (10.6, 9.9),
        ])],
        Icon::Pen => &[
            Closed(&[
                (3.0, 13.0),
                (3.6, 10.2),
                (10.8, 3.0),
                (13.0, 5.2),
                (5.8, 12.4),
            ]),
            Line(&[(9.3, 4.5), (11.5, 6.7)]),
        ],
        Icon::Plus => &[
            Line(&[(8.0, 3.0), (8.0, 13.0)]),
            Line(&[(3.0, 8.0), (13.0, 8.0)]),
        ],
        Icon::Redo => &[
            Line(&[(10.0, 2.5), (13.5, 6.0), (10.0, 9.5)]),
            Line(&[
                (13.5, 6.0),
                (6.0, 6.0),
                (3.6, 7.2),
                (2.8, 9.5),
                (3.6, 11.8),
                (6.0, 13.0),
                (9.0, 13.0),
            ]),
        ],
        Icon::Right => &[FRAME, Line(&[(10.0, 3.0), (10.0, 13.0)])],
        Icon::Rows => &[FRAME, Line(&[(2.0, 8.0), (14.0, 8.0)])],
        Icon::Save => &[
            Closed(&[
                (3.0, 3.0),
                (11.0, 3.0),
                (13.0, 5.0),
                (13.0, 13.0),
                (3.0, 13.0),
            ]),
            Line(&[(5.5, 3.0), (5.5, 6.5), (9.5, 6.5), (9.5, 3.0)]),
            Line(&[(5.5, 13.0), (5.5, 9.5), (10.5, 9.5), (10.5, 13.0)]),
        ],
        Icon::Search => &[Circle(7.0, 7.0, 5.0), Line(&[(11.0, 11.0), (14.0, 14.0)])],
        Icon::Sun => &[
            Circle(8.0, 8.0, 3.0),
            Line(&[(8.0, 1.5), (8.0, 2.5)]),
            Line(&[(8.0, 13.5), (8.0, 14.5)]),
            Line(&[(1.5, 8.0), (2.5, 8.0)]),
            Line(&[(13.5, 8.0), (14.5, 8.0)]),
            Line(&[(3.4, 3.4), (4.1, 4.1)]),
            Line(&[(11.9, 11.9), (12.6, 12.6)]),
            Line(&[(3.4, 12.6), (4.1, 11.9)]),
            Line(&[(11.9, 4.1), (12.6, 3.4)]),
        ],
        Icon::Trash => &[
            Line(&[(3.0, 4.5), (13.0, 4.5)]),
            Line(&[(6.0, 4.5), (6.0, 3.0), (10.0, 3.0), (10.0, 4.5)]),
            Line(&[(4.5, 4.5), (5.0, 13.5), (11.0, 13.5), (11.5, 4.5)]),
        ],
        Icon::Undo => &[
            Line(&[(6.0, 2.5), (2.5, 6.0), (6.0, 9.5)]),
            Line(&[
                (2.5, 6.0),
                (10.0, 6.0),
                (12.4, 7.2),
                (13.2, 9.5),
                (12.4, 11.8),
                (10.0, 13.0),
                (7.0, 13.0),
            ]),
        ],
        Icon::Warning => &[
            Closed(&[(8.0, 2.5), (14.0, 13.2), (2.0, 13.2)]),
            Line(&[(8.0, 6.4), (8.0, 9.6)]),
            Dot(8.0, 11.4),
        ],
        Icon::Word => &[
            Circle(5.0, 7.3, 2.0),
            Line(&[(7.2, 5.0), (7.2, 9.5)]),
            Line(&[(9.4, 2.8), (9.4, 9.5)]),
            Circle(11.6, 7.3, 2.0),
            Line(&[(1.5, 11.0), (1.5, 13.2), (14.5, 13.2), (14.5, 11.0)]),
        ],
        Icon::Up => &[Line(&[(4.0, 10.0), (8.0, 6.0), (12.0, 10.0)])],
    }
}

const FRAME: Part = Closed(&[(2.0, 3.0), (14.0, 3.0), (14.0, 13.0), (2.0, 13.0)]);

/// Draw an icon around `center`; `size` is the width of its grid.
pub(crate) fn paint(painter: &Painter, center: Pos2, size: f32, icon: Icon, color: Color32) {
    let scale = size / 16.0;
    let stroke = Stroke::new(1.45 * scale.max(0.85), color);
    let at = |&(x, y): &(f32, f32)| center + vec2(x - 8.0, y - 8.0) * scale;
    for part in parts(icon) {
        painter.add(match part {
            Line(points) => Shape::line(points.iter().map(at).collect(), stroke),
            Closed(points) => Shape::closed_line(points.iter().map(at).collect(), stroke),
            Circle(x, y, radius) => Shape::circle_stroke(at(&(*x, *y)), radius * scale, stroke),
            Dot(x, y) => Shape::circle_filled(at(&(*x, *y)), 1.1 * scale, color),
        });
    }
}

/// The app's mark: a window with a lit row, like `tools/gen_app_icon.py`.
pub(crate) fn logo(painter: &Painter, center: Pos2, pane: Color32, lamp: Color32, dot: Color32) {
    let part = |x: f32, y: f32, width: f32, height: f32| {
        Rect::from_min_size(center + vec2(x, y), vec2(width, height))
    };
    painter.rect_filled(part(-9.0, -8.0, 6.0, 16.0), 2.0, pane);
    painter.rect_filled(part(-1.0, -8.0, 10.0, 16.0), 2.0, pane);
    painter.rect_filled(part(-7.5, -6.0, 3.0, 2.0), 1.0, lamp);
    painter.rect_filled(part(1.0, 3.0, 4.5, 3.0), 1.0, dot);
}
