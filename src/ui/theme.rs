//! Colors, fonts and metrics. Every component takes them from here, and the
//! tests below check that they stay readable. `docs/DESIGN.md` has the rules.
use crate::settings::{Appearance, TextSize, ThemeChoice};
use eframe::egui::{
    self, Color32, Context, CornerRadius, FontFamily, FontId, Frame, Margin, Shadow, Stroke,
    TextStyle, ThemePreference, ViewportCommand, style::ScrollAnimation, vec2,
};
use starter_editor::SyntaxColors;
use std::{cell::Cell, sync::LazyLock};

/// Corner radii: panes and dialogs, then buttons and fields, then rows.
pub(crate) const PANE_RADIUS: u8 = 10;
pub(crate) const CONTROL_RADIUS: u8 = 7;
pub(crate) const ROW_RADIUS: u8 = 6;
/// Space between panes, and between panes and the window's sides.
pub(crate) const GUTTER: f32 = 6.0;
/// Height of buttons and fields.
pub(crate) const CONTROL_HEIGHT: f32 = 28.0;

/// Text sizes: remarks, controls and body, titles of groups, titles of pages.
pub(crate) const SMALL: f32 = 11.5;
pub(crate) const BODY: f32 = 13.0;
pub(crate) const TITLE: f32 = 15.0;
pub(crate) const HEADING: f32 = 19.0;

const COMPACT_ROW: f32 = 28.0;
const ROOMY_ROW: f32 = 34.0;

/// Yellow (`lamp*`) marks where you are: the selected row, the active tab,
/// keyboard focus, and anything waiting for you. Blue (`accent`, `info`) marks
/// what you can do or what is running. Keep the two apart.
pub(crate) struct Palette {
    /// The window behind the panes: title bar, status line and gutters.
    pub(crate) canvas: Color32,
    pub(crate) pane: Color32,
    /// One step above a pane: fields, hovered rows, dialogs and menus.
    pub(crate) raise: Color32,
    /// Two steps above a pane: badges, key caps, the chosen segment.
    pub(crate) over: Color32,
    pub(crate) text: Color32,
    pub(crate) muted: Color32,
    pub(crate) border: Color32,
    /// The edge of what floats above the window.
    pub(crate) float_border: Color32,
    /// Yellow as a fill, as a line, and as text.
    pub(crate) lamp: Color32,
    pub(crate) lamp_line: Color32,
    pub(crate) lamp_text: Color32,
    /// The selected row.
    pub(crate) active: Color32,
    /// Selected text.
    pub(crate) selection: Color32,
    /// The one primary action of a view, and the text on it.
    pub(crate) accent: Color32,
    pub(crate) on_accent: Color32,
    /// An action that destroys something, and the text on it.
    pub(crate) danger: Color32,
    pub(crate) on_danger: Color32,
    /// Icon buttons: under the pointer, pressed, and switched on with its edge.
    pub(crate) control_hover: Color32,
    pub(crate) control_pressed: Color32,
    pub(crate) control_on: Color32,
    pub(crate) control_on_edge: Color32,
    /// Ordinary buttons with a text.
    pub(crate) button: Color32,
    pub(crate) button_hover: Color32,
    pub(crate) button_pressed: Color32,
    pub(crate) disabled: Color32,
    pub(crate) checkbox: Color32,
    pub(crate) error: Color32,
    pub(crate) warning: Color32,
    pub(crate) success: Color32,
    /// Blue as text, an icon or a spinner.
    pub(crate) info: Color32,
    /// The lines of a chart, in this order.
    pub(crate) series: [Color32; 4],
    /// Code in the editor.
    pub(crate) syntax: SyntaxColors,
    scrim: Color32,
    shadow: Color32,
}

/// `0xRRGGBB` as a color.
const fn hex(rgb: u32) -> Color32 {
    let [_, red, green, blue] = rgb.to_be_bytes();
    Color32::from_rgb(red, green, blue)
}

fn clear(rgb: u32, alpha: u8) -> Color32 {
    let [_, red, green, blue] = rgb.to_be_bytes();
    Color32::from_rgba_unmultiplied(red, green, blue, alpha)
}

/// Comments, strings, numbers, keywords, types, functions, properties, tags.
fn syntax(colors: [u32; 8]) -> SyntaxColors {
    let [
        comment,
        string,
        number,
        keyword,
        type_name,
        function,
        property,
        tag,
    ] = colors.map(hex);
    SyntaxColors {
        comment,
        string,
        number,
        keyword,
        type_name,
        function,
        property,
        tag,
    }
}

static NIGHT: LazyLock<Palette> = LazyLock::new(|| Palette {
    canvas: hex(0x0e1014),
    pane: hex(0x171a20),
    raise: hex(0x1f232b),
    over: hex(0x282d37),
    text: hex(0xdde1e9),
    muted: hex(0x8e96a6),
    border: hex(0x2a2f3a),
    float_border: hex(0x3a4150),
    lamp: hex(0xffc94a),
    lamp_line: hex(0xffc94a),
    lamp_text: hex(0xffd265),
    active: hex(0x2e2c24),
    selection: hex(0x2c4c75),
    accent: hex(0x2070d8),
    on_accent: Color32::WHITE,
    danger: hex(0xc93c35),
    on_danger: Color32::WHITE,
    control_hover: Color32::from_white_alpha(18),
    control_pressed: Color32::from_white_alpha(34),
    control_on: clear(0xffc94a, 30),
    control_on_edge: clear(0xffc94a, 150),
    button: hex(0x282d37),
    button_hover: hex(0x3c414b),
    button_pressed: hex(0x1f232b),
    disabled: hex(0x6b7383),
    checkbox: hex(0x6a7386),
    error: hex(0xff7d74),
    warning: hex(0xf0a95b),
    success: hex(0x5fcf98),
    info: hex(0x4f9dff),
    series: [0x4f9dff, 0x5fcf98, 0xf0a95b, 0xc49bff].map(hex),
    syntax: syntax([
        0x8a93a6, 0xa8d38d, 0xf3a680, 0x7fb4ff, 0x6fd3c4, 0xffd88a, 0xe79dc2, 0x7fb4ff,
    ]),
    scrim: clear(0x07080b, 176),
    shadow: Color32::from_black_alpha(140),
});

static DAY: LazyLock<Palette> = LazyLock::new(|| Palette {
    canvas: hex(0xdfe3e8),
    pane: Color32::WHITE,
    raise: hex(0xf3f5f7),
    over: hex(0xe6e9ee),
    text: hex(0x1a1f28),
    muted: hex(0x586172),
    border: hex(0xdde1e7),
    float_border: hex(0xbcc3ce),
    lamp: hex(0xf5b51b),
    // Darker as a line: the fill color would be too faint to see on white.
    lamp_line: hex(0x855a00),
    lamp_text: hex(0x855a00),
    active: hex(0xfff5de),
    selection: hex(0xc4daf4),
    accent: hex(0x0a5fc9),
    on_accent: Color32::WHITE,
    danger: hex(0xc02b25),
    on_danger: Color32::WHITE,
    control_hover: Color32::from_black_alpha(15),
    control_pressed: Color32::from_black_alpha(31),
    control_on: clear(0xffc94a, 60),
    control_on_edge: hex(0x855a00),
    button: hex(0xe6e9ee),
    button_hover: hex(0xd0d3d8),
    button_pressed: hex(0xcfd4dc),
    disabled: hex(0x858d9b),
    checkbox: hex(0x788294),
    error: hex(0xb02621),
    warning: hex(0x935200),
    success: hex(0x11703f),
    info: hex(0x0a5fc9),
    series: [0x0a5fc9, 0x11703f, 0xb06200, 0x7335b8].map(hex),
    syntax: syntax([
        0x626d7d, 0x3c7420, 0xad4514, 0x0b55b8, 0x08766a, 0x855800, 0xa82f72, 0x0b55b8,
    ]),
    scrim: clear(0x1a1f28, 102),
    shadow: Color32::from_black_alpha(70),
});

static CONTRAST: LazyLock<Palette> = LazyLock::new(|| Palette {
    canvas: Color32::BLACK,
    pane: Color32::BLACK,
    raise: hex(0x0c0c0c),
    over: hex(0x262626),
    text: Color32::WHITE,
    muted: hex(0xd6d6d6),
    border: hex(0x8a8a8a),
    float_border: Color32::WHITE,
    lamp: hex(0xffd84a),
    lamp_line: hex(0xffd84a),
    lamp_text: hex(0xffe27a),
    active: hex(0x332b0f),
    selection: hex(0x1f4f80),
    accent: hex(0x7ec1ff),
    on_accent: Color32::BLACK,
    danger: hex(0xff9d96),
    on_danger: Color32::BLACK,
    control_hover: Color32::from_white_alpha(40),
    control_pressed: Color32::from_white_alpha(64),
    control_on: Color32::TRANSPARENT,
    control_on_edge: hex(0xffd84a),
    button: hex(0x0c0c0c),
    button_hover: hex(0x262626),
    button_pressed: hex(0x404040),
    disabled: hex(0x969696),
    checkbox: Color32::WHITE,
    error: hex(0xff9d96),
    warning: hex(0xffbe70),
    success: hex(0x73f0ae),
    info: hex(0x7ec1ff),
    series: [0x7ec1ff, 0x73f0ae, 0xffbe70, 0xd9bdff].map(hex),
    syntax: syntax([
        0xc0c0c0, 0xbff09c, 0xffb994, 0x8fc4ff, 0x7df0df, 0xffe08a, 0xffaed6, 0x8fc4ff,
    ]),
    scrim: Color32::from_black_alpha(204),
    shadow: Color32::from_black_alpha(140),
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Theme {
    Night,
    Day,
    Contrast,
}

impl Theme {
    pub(crate) fn palette(self) -> &'static Palette {
        match self {
            Self::Night => &NIGHT,
            Self::Day => &DAY,
            Self::Contrast => &CONTRAST,
        }
    }
}

#[derive(Clone, Copy)]
struct Current {
    theme: Theme,
    roomy: bool,
    reduce_motion: bool,
    text_size: TextSize,
}

thread_local! {
    /// What the window being drawn uses. Widgets are far from the settings.
    static CURRENT: Cell<Current> = const {
        Cell::new(Current {
            theme: Theme::Night,
            roomy: false,
            reduce_motion: false,
            text_size: TextSize::Medium,
        })
    };
}

pub(crate) fn current() -> Theme {
    CURRENT.get().theme
}

pub(crate) fn colors() -> &'static Palette {
    current().palette()
}

/// Height of rows in lists and trees.
pub(crate) fn row_height() -> f32 {
    if CURRENT.get().roomy {
        ROOMY_ROW
    } else {
        COMPACT_ROW
    }
}

/// How long a movement takes: `seconds`, or no time if the user wants no motion.
pub(crate) fn motion(seconds: f32) -> f32 {
    if CURRENT.get().reduce_motion {
        0.0
    } else {
        seconds
    }
}

pub(crate) const MEDIUM: &str = "medium";
pub(crate) const SEMIBOLD: &str = "semibold";

pub(crate) fn sans(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Names of controls and of what is active.
pub(crate) fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

/// Titles.
pub(crate) fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// Code, keys and numbers in columns.
pub(crate) fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// The font of the editor and the height of its lines.
pub(crate) fn editor_text() -> (FontId, f32) {
    let (size, line) = match CURRENT.get().text_size {
        TextSize::Small => (12.0, 18.0),
        TextSize::Medium => (13.0, 20.0),
        TextSize::Large => (16.0, 25.0),
    };
    (mono(size), line)
}

/// The frame of dialogs, toasts and other things that float above the window.
pub(crate) fn floating(margin: impl Into<Margin>) -> Frame {
    let colors = colors();
    Frame::new()
        .fill(colors.raise)
        .stroke(Stroke::new(1.0, colors.float_border))
        .corner_radius(PANE_RADIUS)
        .shadow(shadow(colors))
        .inner_margin(margin)
}

/// What lies between a dialog and the window behind it.
pub(crate) fn scrim() -> Color32 {
    colors().scrim
}

fn shadow(colors: &Palette) -> Shadow {
    Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: colors.shadow,
    }
}

/// Before the first frame.
pub(crate) fn configure(ctx: &Context) {
    apply_styles(ctx, Theme::Night, false);
}

/// Apply the settings to the frame about to be drawn.
pub(crate) fn begin_frame(ctx: &Context, appearance: &Appearance) {
    let contrast = appearance.theme == ThemeChoice::HighContrast;
    // egui knows a dark and a light theme; its dark one is either of ours.
    let dark = if contrast {
        Theme::Contrast
    } else {
        Theme::Night
    };
    let id = egui::Id::unique("applied-appearance");
    let applied = ctx.data(|data| data.get_temp::<Appearance>(id));
    if applied != Some(*appearance) {
        ctx.data_mut(|data| data.insert_temp(id, *appearance));
        ctx.set_theme(match appearance.theme {
            ThemeChoice::System => ThemePreference::System,
            ThemeChoice::Light => ThemePreference::Light,
            ThemeChoice::Dark | ThemeChoice::HighContrast => ThemePreference::Dark,
        });
        // The system draws the title bar on Windows and Linux.
        ctx.send_viewport_cmd(ViewportCommand::SetTheme(match appearance.theme {
            ThemeChoice::System => egui::SystemTheme::SystemDefault,
            ThemeChoice::Light => egui::SystemTheme::Light,
            ThemeChoice::Dark | ThemeChoice::HighContrast => egui::SystemTheme::Dark,
        }));
        apply_styles(ctx, dark, appearance.reduce_motion);
    }
    CURRENT.set(Current {
        theme: match ctx.theme() {
            egui::Theme::Light => Theme::Day,
            egui::Theme::Dark => dark,
        },
        roomy: appearance.roomy,
        reduce_motion: appearance.reduce_motion,
        text_size: appearance.text_size,
    });
}

fn apply_styles(ctx: &Context, dark: Theme, reduce_motion: bool) {
    ctx.set_style_of(egui::Theme::Dark, style(dark, reduce_motion));
    ctx.set_style_of(egui::Theme::Light, style(Theme::Day, reduce_motion));
}

fn style(theme: Theme, reduce_motion: bool) -> egui::Style {
    let mut style = egui::Style {
        visuals: visuals(theme),
        ..Default::default()
    };
    style.spacing.item_spacing = vec2(8.0, 0.0);
    style.spacing.button_padding = vec2(12.0, 4.0);
    style.spacing.interact_size = vec2(20.0, CONTROL_HEIGHT);
    style.spacing.menu_margin = Margin::same(5);
    style.spacing.slider_width = 180.0;
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.scroll.floating_allocated_width = 0.0;
    style.spacing.combo_height = 320.0;
    style.interaction.tooltip_delay = 0.38;
    if reduce_motion {
        style.animation_time = 0.0;
        style.scroll_animation = ScrollAnimation::none();
    }
    style.text_styles = [
        (TextStyle::Small, sans(SMALL)),
        (TextStyle::Body, sans(BODY)),
        (TextStyle::Button, medium(BODY)),
        (TextStyle::Heading, semibold(HEADING)),
        (TextStyle::Monospace, mono(12.5)),
    ]
    .into();
    style
}

fn visuals(theme: Theme) -> egui::Visuals {
    let colors = theme.palette();
    let mut visuals = if theme == Theme::Day {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = colors.pane;
    visuals.window_fill = colors.raise;
    visuals.window_stroke = Stroke::new(1.0, colors.float_border);
    visuals.window_corner_radius = CornerRadius::same(PANE_RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(PANE_RADIUS);
    visuals.window_shadow = shadow(colors);
    visuals.popup_shadow = shadow(colors);
    visuals.selection.bg_fill = colors.selection;
    visuals.selection.stroke = Stroke::new(1.0, colors.text);
    visuals.text_edit_bg_color = Some(colors.raise);
    visuals.extreme_bg_color = colors.raise;
    visuals.faint_bg_color = colors.raise;
    visuals.weak_text_color = Some(colors.muted);
    visuals.hyperlink_color = colors.info;
    visuals.error_fg_color = colors.error;
    visuals.warn_fg_color = colors.warning;
    visuals.text_cursor.stroke = Stroke::new(1.5, colors.text);
    visuals.slider_trailing_fill = true;
    let widgets = &mut visuals.widgets;
    for (widget, fill) in [
        (&mut widgets.noninteractive, colors.raise),
        (&mut widgets.inactive, colors.button),
        (&mut widgets.hovered, colors.button_hover),
        (&mut widgets.active, colors.button_pressed),
        (&mut widgets.open, colors.button_hover),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke = Stroke::new(1.0, colors.text);
        widget.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        widget.expansion = 0.0;
    }
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, colors.border);
    if theme == Theme::Contrast {
        // Fills hardly show on black; the border carries every state.
        widgets.inactive.bg_stroke = Stroke::new(1.0, colors.border);
        widgets.hovered.bg_stroke = Stroke::new(1.0, colors.text);
        widgets.active.bg_stroke = Stroke::new(1.0, colors.text);
        widgets.open.bg_stroke = Stroke::new(1.0, colors.text);
    }
    visuals
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Theme; 3] = [Theme::Night, Theme::Day, Theme::Contrast];

    /// The contrast ratio of WCAG 2, from 1 to 21.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |color: Color32| {
            let channel = |value: u8| {
                let value = f32::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Add a pair here when a component combines colors in a new way.
    #[test]
    fn text_is_readable_in_every_theme() {
        for theme in ALL {
            let colors = theme.palette();
            let mut pairs = vec![
                ("text on an action", colors.on_accent, colors.accent),
                ("text on a danger", colors.on_danger, colors.danger),
                ("text on a button", colors.text, colors.button),
                ("text on a hovered button", colors.text, colors.button_hover),
                (
                    "text on a pressed button",
                    colors.text,
                    colors.button_pressed,
                ),
                ("text on a selected row", colors.text, colors.active),
                ("muted on a selected row", colors.muted, colors.active),
                ("text on selected text", colors.text, colors.selection),
                ("muted on a badge", colors.muted, colors.over),
                ("lamp on a selected row", colors.lamp_text, colors.active),
            ];
            for (surface, fill) in [
                ("canvas", colors.canvas),
                ("pane", colors.pane),
                ("raised surface", colors.raise),
            ] {
                for color in [
                    colors.text,
                    colors.muted,
                    colors.lamp_text,
                    colors.error,
                    colors.warning,
                    colors.success,
                    colors.info,
                ] {
                    pairs.push((surface, color, fill));
                }
            }
            for (name, foreground, background) in pairs {
                let ratio = contrast(foreground, background);
                assert!(
                    ratio >= 4.5,
                    "{theme:?}: {foreground:?} as {name} is {ratio:.2}:1"
                );
            }
        }
    }

    /// On the pane, the line of the caret, and what is selected.
    #[test]
    fn code_is_readable_in_every_theme() {
        for theme in ALL {
            let colors = theme.palette();
            let tint = colors
                .text
                .gamma_multiply(starter_editor::CURRENT_LINE_TINT);
            let line = colors.pane.blend(tint);
            let code = colors.syntax;
            for color in [
                colors.text,
                code.comment,
                code.string,
                code.number,
                code.keyword,
                code.type_name,
                code.function,
                code.property,
                code.tag,
            ] {
                for (surface, least) in [(colors.pane, 4.5), (line, 4.5), (colors.selection, 2.5)] {
                    let ratio = contrast(color, surface);
                    assert!(ratio >= least, "{theme:?}: {color:?} is {ratio:.2}:1");
                }
            }
        }
    }

    /// Lines and shapes carry meaning without text: 3:1 is enough, but needed.
    #[test]
    fn marks_can_be_seen_in_every_theme() {
        for theme in ALL {
            let colors = theme.palette();
            let marks = colors.series.into_iter();
            for mark in marks.chain([colors.lamp_line, colors.checkbox]) {
                for surface in [colors.pane, colors.raise] {
                    let ratio = contrast(mark, surface);
                    assert!(ratio >= 3.0, "{theme:?}: {mark:?} is {ratio:.2}:1");
                }
            }
        }
    }

    #[test]
    fn a_badge_is_readable_on_its_tint() {
        for theme in ALL {
            let colors = theme.palette();
            for color in [colors.error, colors.warning, colors.success, colors.info] {
                let tint = colors
                    .pane
                    .blend(color.gamma_multiply(super::super::widgets::TINT));
                let ratio = contrast(color, tint);
                assert!(ratio >= 4.5, "{theme:?}: {color:?} is {ratio:.2}:1");
            }
        }
    }

    #[test]
    fn settings_take_effect_in_the_same_frame() {
        let ctx = Context::default();
        configure(&ctx);
        let mut appearance = Appearance::default();
        for (choice, theme) in [
            (ThemeChoice::Light, Theme::Day),
            (ThemeChoice::HighContrast, Theme::Contrast),
            (ThemeChoice::Dark, Theme::Night),
        ] {
            appearance.theme = choice;
            begin_frame(&ctx, &appearance);
            assert_eq!(current(), theme);
            assert_eq!(ctx.global_style().visuals.panel_fill, theme.palette().pane);
        }
        assert!(motion(0.2) > 0.0 && row_height() == COMPACT_ROW);
        appearance.reduce_motion = true;
        appearance.roomy = true;
        begin_frame(&ctx, &appearance);
        assert!(motion(0.2) == 0.0 && row_height() == ROOMY_ROW);
        assert_eq!(ctx.global_style().scroll_animation, ScrollAnimation::none());
    }
}
