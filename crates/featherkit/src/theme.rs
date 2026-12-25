//! Built-in color themes and design tokens.
//!
//! The four palettes follow the default themes of the Winc editor (also built on CPUI): a calm
//! frame color around raised cards, neutral grey selection, and a restrained blue accent. Each
//! theme only defines a handful of base colors; every other token is derived with the same
//! ink-over-card ratios so light and dark themes keep identical hierarchy.
//!
//! This is the only UI module permitted to hold literal color values; widgets read semantic
//! tokens from `ui.theme()` and the helpers below.

use cpui::{Color, Theme};
use featherkit_core::highlight::TokenKind;
use serde::{Deserialize, Deserializer, Serialize};

use crate::settings::Settings;

const WHITE: Color = Color::hex(0xffffff);
const BLACK: Color = Color::hex(0x000000);

/// Default body font size (logical pixels), as in Winc's interface.
pub const DEFAULT_FONT_SIZE: f32 = 13.0;

/// Corner radius of the window cards (sidebar and content).
pub const RADIUS_CARD: f32 = 10.0;
/// Corner radius of large floating cards (settings, dialogs) and settings groups.
pub const RADIUS_PANEL: f32 = 12.0;
/// Corner radius of rows, buttons and tab pills.
pub const RADIUS_ROW: f32 = 6.0;
/// Gap between the window edge and the cards, and between the two cards.
pub const ISLAND_GAP: f32 = 6.0;

/// Base colors of one theme.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tokens {
    dark: bool,
    /// Window frame: margins around the cards, title bar and status bar.
    frame: Color,
    /// Sidebar and content cards, inputs.
    card: Color,
    /// Floating layers (tooltips).
    popup: Color,
    text: Color,
    text_muted: Color,
    /// Solid accent fill (primary buttons, switches, checkboxes).
    accent: Color,
    /// Selected text background.
    selection: Color,
    error: Color,
    warning: Color,
    success: Color,
}

/// "Daylight": the default light theme, a slightly grey white.
const DAYLIGHT: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xE9EBEF),
    card: Color::hex(0xFBFBFC),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x24272E),
    text_muted: Color::hex(0x5C6370),
    accent: Color::hex(0x2B66D2),
    selection: Color::hex(0xC9DCFA),
    error: Color::hex(0xC2373A),
    warning: Color::hex(0x9A6200),
    success: Color::hex(0x16805F),
};

/// "Rice Paper": the warm light theme, off-white paper and warm grey text.
const PAPER: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xEAE6DE),
    card: Color::hex(0xF7F4EE),
    popup: Color::hex(0xFCFAF6),
    text: Color::hex(0x2A2824),
    text_muted: Color::hex(0x5F5A52),
    accent: Color::hex(0x2A62C8),
    selection: Color::hex(0xD6E0EE),
    error: Color::hex(0xBB3434),
    warning: Color::hex(0x935C00),
    success: Color::hex(0x157A5A),
};

/// "Night Flight": the default dark theme, a blue-grey charcoal.
const NIGHT: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x15171C),
    card: Color::hex(0x1B1E24),
    popup: Color::hex(0x23272E),
    text: Color::hex(0xD4D8DF),
    text_muted: Color::hex(0x959CA8),
    accent: Color::hex(0x3D6FC4),
    selection: Color::hex(0x2C4468),
    error: Color::hex(0xF07F7F),
    warning: Color::hex(0xE2BA6A),
    success: Color::hex(0x5FBFA0),
};

/// "Distant Hills": the soft dark theme, a lighter slate with lower contrast.
const SLATE: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x1E2127),
    card: Color::hex(0x252930),
    popup: Color::hex(0x2C3038),
    text: Color::hex(0xCED3DB),
    text_muted: Color::hex(0x99A0AC),
    accent: Color::hex(0x4472C2),
    selection: Color::hex(0x35496B),
    error: Color::hex(0xF08585),
    warning: Color::hex(0xE2BD70),
    success: Color::hex(0x66C2A5),
};

/// Light theme choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LightTheme {
    #[default]
    Daylight,
    Paper,
}

/// Dark theme choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DarkTheme {
    #[default]
    Night,
    Slate,
}

impl LightTheme {
    /// All light themes in display order.
    pub const ALL: [LightTheme; 2] = [LightTheme::Daylight, LightTheme::Paper];

    /// Fluent id of the display name.
    pub const fn label_id(self) -> &'static str {
        match self {
            LightTheme::Daylight => "theme-daylight",
            LightTheme::Paper => "theme-paper",
        }
    }

    const fn tokens(self) -> Tokens {
        match self {
            LightTheme::Daylight => DAYLIGHT,
            LightTheme::Paper => PAPER,
        }
    }

    /// Preview swatch: `(frame, card, accent, text)`.
    pub const fn swatch(self) -> ThemeSwatch {
        swatch(self.tokens())
    }
}

impl DarkTheme {
    /// All dark themes in display order.
    pub const ALL: [DarkTheme; 2] = [DarkTheme::Night, DarkTheme::Slate];

    /// Fluent id of the display name.
    pub const fn label_id(self) -> &'static str {
        match self {
            DarkTheme::Night => "theme-night",
            DarkTheme::Slate => "theme-slate",
        }
    }

    const fn tokens(self) -> Tokens {
        match self {
            DarkTheme::Night => NIGHT,
            DarkTheme::Slate => SLATE,
        }
    }

    /// Preview swatch used by the theme picker.
    pub const fn swatch(self) -> ThemeSwatch {
        swatch(self.tokens())
    }
}

/// Colors drawn in a theme preview tile (a miniature window).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeSwatch {
    pub frame: Color,
    pub card: Color,
    pub accent: Color,
    pub text: Color,
    pub line: Color,
}

const fn swatch(t: Tokens) -> ThemeSwatch {
    let ink = if t.dark { WHITE } else { BLACK };
    ThemeSwatch {
        frame: t.frame,
        card: t.card,
        accent: t.accent,
        text: t.text_muted,
        line: mix(ink, t.card, if t.dark { 0.12 } else { 0.1 }),
    }
}

impl<'de> Deserialize<'de> for LightTheme {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(d)?.as_str() {
            "paper" => LightTheme::Paper,
            _ => LightTheme::Daylight,
        })
    }
}

impl<'de> Deserialize<'de> for DarkTheme {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(d)?.as_str() {
            "slate" => DarkTheme::Slate,
            _ => DarkTheme::Night,
        })
    }
}

/// Lays `fg` over the opaque `bg` at `t` (0–1), giving an opaque color.
const fn mix(fg: Color, bg: Color, t: f32) -> Color {
    Color {
        r: bg.r + (fg.r - bg.r) * t,
        g: bg.g + (fg.g - bg.g) * t,
        b: bg.b + (fg.b - bg.b) * t,
        a: 1.0,
    }
}

/// Even control heights keep centered text off half pixels.
fn even(v: f32) -> f32 {
    (v / 2.0).round() * 2.0
}

/// Builds the CPUI theme for `t` with body text of `font_size`.
fn build(t: Tokens, font_size: f32, compact: bool) -> Theme {
    let dark = t.dark;
    let ink = if dark { WHITE } else { BLACK };
    let base = if dark { Theme::dark() } else { Theme::light() };
    // Text on a solid status color: white on the saturated light-theme colors, the frame color
    // on the pale dark-theme ones.
    let on_status = if dark { t.frame } else { WHITE };
    let (hover, active) = if dark {
        (t.error.mix(WHITE, 0.12), t.error.mix(BLACK, 0.12))
    } else {
        (t.error.mix(BLACK, 0.12), t.error.mix(BLACK, 0.24))
    };
    let theme = Theme {
        background: t.frame,
        foreground: t.text,
        surface: t.card,
        muted: mix(ink, t.card, if dark { 0.10 } else { 0.06 }),
        muted_foreground: t.text_muted,
        border: mix(ink, t.card, if dark { 0.085 } else { 0.1 }),
        border_strong: mix(ink, t.card, if dark { 0.17 } else { 0.2 }),
        secondary: mix(ink, t.card, if dark { 0.075 } else { 0.05 }),
        secondary_foreground: t.text,
        danger: t.error,
        danger_hover: hover,
        danger_active: active,
        danger_foreground: on_status,
        success: t.success,
        success_foreground: on_status,
        warning: t.warning,
        warning_foreground: on_status,
        shadow: BLACK.alpha(if dark { 0.45 } else { 0.08 }),
        scrim: BLACK.alpha(if dark { 0.45 } else { 0.16 }),
        tooltip: t.popup,
        tooltip_foreground: t.text,
        ..base
    }
    .with_accent(t.accent);

    let size = font_size.clamp(12.0, 18.0);
    let grow = size.max(DEFAULT_FONT_SIZE) / DEFAULT_FONT_SIZE;
    let theme = Theme {
        accent_foreground: WHITE,
        ring: t.accent.alpha(if dark { 0.5 } else { 0.32 }),
        selection: t.selection,
        font_size: size,
        font_size_sm: size - 1.0,
        font_size_heading: size + 3.0,
        font_size_title: size + 8.0,
        radius_sm: 4.0,
        radius: RADIUS_ROW,
        radius_lg: RADIUS_CARD,
        control_height_sm: even(24.0 * grow),
        control_height: even(28.0 * grow),
        control_height_lg: even(34.0 * grow),
        row_height: even(28.0 * grow),
        spacing: 8.0,
        motion: 0.14,
        ..theme
    };
    if compact { theme.compact() } else { theme }
}

/// Builds the paired `(light, dark)` CPUI themes for the current user settings.
pub fn build_themes(settings: &Settings) -> (Theme, Theme) {
    let size = settings.font_size;
    let compact = settings.compact;
    (
        build(settings.light_theme.tokens(), size, compact),
        build(settings.dark_theme.tokens(), size, compact),
    )
}

/// Ink used to derive layered colors: white on dark themes, black on light ones.
pub fn ink(t: &Theme) -> Color {
    if t.is_dark() { WHITE } else { BLACK }
}

/// Background of a settings group or an embedded panel, one step off the card.
pub fn group_bg(t: &Theme) -> Color {
    t.surface
        .mix(ink(t), if t.is_dark() { 0.035 } else { 0.03 })
}

/// Translucent hover fill for rows and flat buttons.
pub fn hover_bg(t: &Theme) -> Color {
    ink(t).alpha(if t.is_dark() { 0.05 } else { 0.045 })
}

/// Faint text: placeholders, shortcut hints, group captions.
pub fn text_dim(t: &Theme) -> Color {
    t.muted_foreground.mix(t.surface, 0.38)
}

/// Fill of the current tab pill: the card tinted with a little accent (Winc draws tabs without a
/// border, separating active from hovered by solid tint vs translucent grey).
pub fn tab_fill(t: &Theme) -> Color {
    t.surface
        .mix(t.accent, if t.is_dark() { 0.24 } else { 0.1 })
}

/// Vertical hairline between two adjacent plain (neither active nor hovered) tabs.
pub fn tab_divider(t: &Theme) -> Color {
    ink(t).alpha(if t.is_dark() { 0.08 } else { 0.1 })
}

/// Translucent scrollbar thumb color at rest (Winc's `Palette::scrollbar`).
pub fn scrollbar(t: &Theme) -> Color {
    ink(t).alpha(if t.is_dark() { 0.16 } else { 0.18 })
}

/// Translucent scrollbar thumb color when hovered or dragged (Winc's `Palette::scrollbar_active`).
pub fn scrollbar_active(t: &Theme) -> Color {
    ink(t).alpha(if t.is_dark() { 0.32 } else { 0.36 })
}

/// Accent suitable for thin lines, icons and link text (lighter than the fill on dark themes).
pub fn accent_line(t: &Theme) -> Color {
    if t.is_dark() {
        t.accent.mix(WHITE, 0.32)
    } else {
        t.accent
    }
}

/// Theme-derived colors for structured-text syntax highlighting.
///
/// `foreground` is used by read-only rich-text views; `background` is a translucent fill painted
/// behind editable text so the user's own foreground color stays legible while typing.
pub struct SyntaxPalette {
    foreground: [Color; 8],
    background: [Color; 8],
}

impl SyntaxPalette {
    fn index(kind: TokenKind) -> usize {
        match kind {
            TokenKind::Key => 0,
            TokenKind::String => 1,
            TokenKind::Number => 2,
            TokenKind::Keyword => 3,
            TokenKind::Punctuation => 4,
            TokenKind::Comment => 5,
            TokenKind::Tag => 6,
            TokenKind::Variable => 7,
        }
    }

    pub fn foreground(&self, kind: TokenKind) -> Color {
        self.foreground[Self::index(kind)]
    }

    pub fn background(&self, kind: TokenKind) -> Color {
        self.background[Self::index(kind)]
    }
}

/// Builds a syntax palette from the active theme, keeping contrast in both light and dark modes.
pub fn syntax_palette(t: &Theme) -> SyntaxPalette {
    let dark = t.is_dark();
    let light_ink = if dark { WHITE } else { BLACK };
    let foreground = [
        t.accent.mix(light_ink, if dark { 0.45 } else { 0.18 }),
        t.success.mix(t.foreground, if dark { 0.20 } else { 0.45 }),
        t.warning.mix(t.foreground, if dark { 0.20 } else { 0.55 }),
        t.danger.mix(light_ink, if dark { 0.35 } else { 0.20 }),
        t.muted_foreground,
        text_dim(t),
        t.accent.mix(light_ink, if dark { 0.25 } else { 0.35 }),
        t.warning.mix(light_ink, if dark { 0.30 } else { 0.15 }),
    ];
    let alpha = if dark { 0.22 } else { 0.18 };
    let background = [
        t.accent.alpha(alpha),
        t.success.alpha(alpha),
        t.warning.alpha(alpha),
        t.danger.alpha(alpha),
        t.muted_foreground.alpha(alpha * 0.6),
        t.muted_foreground.alpha(alpha * 0.5),
        t.accent.alpha(alpha * 0.85),
        t.warning.alpha(alpha * 0.9),
    ];
    SyntaxPalette {
        foreground,
        background,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        let lin = |x: f32| {
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_keeps_readable_text_and_hierarchy() {
        for t in [DAYLIGHT, PAPER, NIGHT, SLATE] {
            let theme = build(t, DEFAULT_FONT_SIZE, false);
            assert_eq!(theme.is_dark(), t.dark);
            assert!(contrast(theme.foreground, theme.surface) >= 7.0);
            assert!(contrast(theme.muted_foreground, theme.surface) >= 4.5);
            assert!(contrast(theme.accent_foreground, theme.accent) >= 4.0);
            assert_ne!(theme.background, theme.surface);
            assert_ne!(theme.muted, theme.surface);
        }
    }

    #[test]
    fn sizes_follow_font_size() {
        let base = build(DAYLIGHT, 13.0, false);
        assert_eq!(base.control_height, 28.0);
        assert_eq!(base.font_size_sm, 12.0);
        let large = build(DAYLIGHT, 16.0, false);
        assert!(large.control_height > base.control_height);
        let dense = build(DAYLIGHT, 13.0, true);
        assert!(dense.control_height < base.control_height);
    }

    #[test]
    fn unknown_theme_ids_fall_back_to_defaults() {
        #[derive(Deserialize)]
        struct Probe {
            light: LightTheme,
            dark: DarkTheme,
        }
        let p: Probe = toml::from_str("light = \"neon\"\ndark = \"slate\"").unwrap();
        assert_eq!(p.light, LightTheme::Daylight);
        assert_eq!(p.dark, DarkTheme::Slate);
    }
}
