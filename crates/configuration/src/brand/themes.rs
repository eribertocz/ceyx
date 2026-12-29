//! The four themes and the values of DSG-2.3 the tests of the brand read in each (DSG-2.3,
//! DSG-2.5): the surfaces, the texts, the state colors and the highlight, and the step of the
//! brand scale that takes the place of the indigo in each brand value; and the roles of the
//! left bar and of the hero (DSG-12.1).

use std::fmt;

use super::color::BrandColor;
use super::names::Deep;
use super::scale::BrandScale;

/// One of the four themes (DSG-1.2), in the order the tests run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    /// `light`.
    Light,
    /// `dark`.
    Dark,
    /// `high-contrast-light`.
    HighContrastLight,
    /// `high-contrast-dark`.
    HighContrastDark,
}

impl Theme {
    /// The four themes, in the order the tests run.
    pub(super) const ALL: [Self; 4] = [
        Self::Light,
        Self::Dark,
        Self::HighContrastLight,
        Self::HighContrastDark,
    ];

    /// The name of the theme in data.
    ///
    /// ```
    /// use ceyx_configuration::brand::Theme;
    ///
    /// assert_eq!(Theme::HighContrastDark.as_str(), "high-contrast-dark");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::HighContrastLight => "high-contrast-light",
            Self::HighContrastDark => "high-contrast-dark",
        }
    }

    /// Whether the theme is a high-contrast one (DSG-1.5).
    pub(super) const fn is_high_contrast(self) -> bool {
        matches!(self, Self::HighContrastLight | Self::HighContrastDark)
    }

    /// The values of DSG-2.3 of the theme.
    pub(super) const fn values(self) -> &'static ThemeValues {
        match self {
            Self::Light => &LIGHT,
            Self::Dark => &DARK,
            Self::HighContrastLight => &HIGH_CONTRAST_LIGHT,
            Self::HighContrastDark => &HIGH_CONTRAST_DARK,
        }
    }
}

impl fmt::Display for Theme {
    /// Writes the name of the theme in data.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A value of a theme: a step of the brand scale, or a color of its own.
#[derive(Clone, Copy, Debug)]
pub(super) enum BrandValue {
    /// The step of this index of the brand scale.
    Step(usize),
    /// A value that is not of the brand scale.
    Fixed(BrandColor),
}

impl BrandValue {
    /// The color with the brand scale `scale`.
    const fn in_scale(self, scale: &BrandScale) -> BrandColor {
        match self {
            Self::Step(step) => scale[step],
            Self::Fixed(color) => color,
        }
    }
}

/// The values of the left bar and of the hero in one theme (DSG-12.1).
#[derive(Debug)]
struct DeepValues {
    /// `bar-surface`.
    bar_surface: BrandValue,
    /// `bar-text`.
    bar_text: BrandValue,
    /// `bar-glow`.
    bar_glow: BrandValue,
    /// `bar-selected-surface`.
    bar_selected_surface: BrandValue,
    /// `bar-selected-text`.
    bar_selected_text: BrandValue,
    /// `hero-surface`.
    hero_surface: BrandValue,
    /// `hero-text`.
    hero_text: BrandValue,
    /// `hero-glow`.
    hero_glow: BrandValue,
}

/// The values of one theme that the tests of the brand read.
#[derive(Debug)]
pub(super) struct ThemeValues {
    /// `surface-sunken`, `surface`, `surface-raised-1` and `surface-raised-2`.
    pub(super) surfaces: [BrandColor; 4],
    /// `text`.
    pub(super) text: BrandColor,
    /// `text-muted`.
    pub(super) text_muted: BrandColor,
    /// `text-on-action`.
    pub(super) text_on_action: BrandColor,
    /// `positive`, `negative`, `warning` and `highlight`.
    pub(super) states: [BrandColor; 4],
    /// The index of the step of `action` and `focus`.
    action_step: usize,
    /// The index of the step of `selection`.
    selection_step: usize,
    /// The index of the step of the text of `chip-filter`.
    chip_text_step: usize,
    /// The surface of `chip-filter`.
    chip_surface: BrandValue,
    /// The values of the left bar and of the hero.
    deep: DeepValues,
}

impl ThemeValues {
    /// `action` and `focus` with the brand scale `scale`.
    pub(super) const fn action(&self, scale: &BrandScale) -> BrandColor {
        scale[self.action_step]
    }

    /// `selection` with the brand scale `scale`.
    pub(super) const fn selection(&self, scale: &BrandScale) -> BrandColor {
        scale[self.selection_step]
    }

    /// The text and the surface of `chip-filter` with the brand scale `scale`.
    pub(super) const fn chip_filter(&self, scale: &BrandScale) -> (BrandColor, BrandColor) {
        (
            scale[self.chip_text_step],
            self.chip_surface.in_scale(scale),
        )
    }

    /// The value of `role` of the left bar or of the hero with the brand scale `scale`.
    pub(super) const fn deep(&self, role: Deep, scale: &BrandScale) -> BrandColor {
        let value = match role {
            Deep::BarSurface => self.deep.bar_surface,
            Deep::BarText => self.deep.bar_text,
            Deep::BarGlow => self.deep.bar_glow,
            Deep::BarSelectedSurface => self.deep.bar_selected_surface,
            Deep::BarSelectedText => self.deep.bar_selected_text,
            Deep::HeroSurface => self.deep.hero_surface,
            Deep::HeroText => self.deep.hero_text,
            Deep::HeroGlow => self.deep.hero_glow,
        };
        value.in_scale(scale)
    }
}

/// White, `#ffffff`.
const WHITE: BrandColor = BrandColor::new(0xff, 0xff, 0xff);
/// Black, `#000000`: every surface of the high-contrast dark theme.
const BLACK: BrandColor = BrandColor::new(0x00, 0x00, 0x00);
/// The darkest gray, `#0c0e16`.
const DARKEST: BrandColor = BrandColor::new(0x0c, 0x0e, 0x16);
/// The gray of `text` in the light theme and of `surface` in the dark one, `#191b26`.
const INK: BrandColor = BrandColor::new(0x19, 0x1b, 0x26);
/// The gray of the raised surfaces of the dark theme, `#232632`.
const RAISED: BrandColor = BrandColor::new(0x23, 0x26, 0x32);
/// The gray of the muted text on black and of `bar-text` in the dark theme, `#c7cad5`.
const SOFT: BrandColor = BrandColor::new(0xc7, 0xca, 0xd5);

/// The values of `light`.
const LIGHT: ThemeValues = ThemeValues {
    surfaces: [BrandColor::new(0xf9, 0xfa, 0xfd), WHITE, WHITE, WHITE],
    text: INK,
    text_muted: BrandColor::new(0x59, 0x5d, 0x6c),
    text_on_action: WHITE,
    states: [
        BrandColor::new(0x0b, 0x7a, 0x3b),
        BrandColor::new(0xc6, 0x28, 0x28),
        BrandColor::new(0x8a, 0x53, 0x00),
        BrandColor::new(0xf4, 0x72, 0x30),
    ],
    action_step: 5,
    selection_step: 0,
    chip_text_step: 7,
    chip_surface: BrandValue::Step(0),
    deep: DeepValues {
        bar_surface: BrandValue::Step(8),
        bar_text: BrandValue::Step(1),
        bar_glow: BrandValue::Step(7),
        bar_selected_surface: BrandValue::Step(6),
        bar_selected_text: BrandValue::Fixed(WHITE),
        hero_surface: BrandValue::Step(8),
        hero_text: BrandValue::Fixed(WHITE),
        hero_glow: BrandValue::Step(5),
    },
};

/// The values of `dark`.
const DARK: ThemeValues = ThemeValues {
    surfaces: [DARKEST, INK, RAISED, RAISED],
    text: BrandColor::new(0xf2, 0xf3, 0xf8),
    text_muted: BrandColor::new(0xa1, 0xa4, 0xb2),
    text_on_action: BrandColor::new(0x12, 0x15, 0x40),
    states: [
        BrandColor::new(0x3e, 0xcf, 0x7a),
        BrandColor::new(0xff, 0x7b, 0x72),
        BrandColor::new(0xfc, 0xb4, 0x53),
        BrandColor::new(0xe7, 0x66, 0x24),
    ],
    action_step: 3,
    selection_step: 8,
    chip_text_step: 1,
    chip_surface: BrandValue::Step(8),
    deep: DeepValues {
        bar_surface: BrandValue::Fixed(INK),
        bar_text: BrandValue::Fixed(SOFT),
        bar_glow: BrandValue::Step(8),
        bar_selected_surface: BrandValue::Step(6),
        bar_selected_text: BrandValue::Fixed(WHITE),
        hero_surface: BrandValue::Step(8),
        hero_text: BrandValue::Fixed(WHITE),
        hero_glow: BrandValue::Step(6),
    },
};

/// The values of `high-contrast-light`.
const HIGH_CONTRAST_LIGHT: ThemeValues = ThemeValues {
    surfaces: [WHITE; 4],
    text: DARKEST,
    text_muted: BrandColor::new(0x34, 0x37, 0x46),
    text_on_action: WHITE,
    states: [
        BrandColor::new(0x0b, 0x5a, 0x2a),
        BrandColor::new(0x8e, 0x16, 0x16),
        BrandColor::new(0x6b, 0x40, 0x00),
        BrandColor::new(0xc8, 0x51, 0x01),
    ],
    action_step: 7,
    selection_step: 0,
    chip_text_step: 7,
    chip_surface: BrandValue::Fixed(WHITE),
    deep: DeepValues {
        bar_surface: BrandValue::Fixed(WHITE),
        bar_text: BrandValue::Fixed(DARKEST),
        bar_glow: BrandValue::Fixed(WHITE),
        bar_selected_surface: BrandValue::Step(0),
        bar_selected_text: BrandValue::Fixed(DARKEST),
        hero_surface: BrandValue::Fixed(WHITE),
        hero_text: BrandValue::Fixed(DARKEST),
        hero_glow: BrandValue::Fixed(WHITE),
    },
};

/// The values of `high-contrast-dark`.
const HIGH_CONTRAST_DARK: ThemeValues = ThemeValues {
    surfaces: [BLACK; 4],
    text: WHITE,
    text_muted: SOFT,
    text_on_action: BLACK,
    states: [
        BrandColor::new(0x86, 0xef, 0xac),
        BrandColor::new(0xfc, 0xa5, 0xa5),
        BrandColor::new(0xfd, 0xe6, 0x8a),
        BrandColor::new(0xf4, 0x72, 0x30),
    ],
    action_step: 2,
    selection_step: 8,
    chip_text_step: 2,
    chip_surface: BrandValue::Fixed(BLACK),
    deep: DeepValues {
        bar_surface: BrandValue::Fixed(BLACK),
        bar_text: BrandValue::Fixed(WHITE),
        bar_glow: BrandValue::Fixed(BLACK),
        bar_selected_surface: BrandValue::Step(8),
        bar_selected_text: BrandValue::Fixed(WHITE),
        hero_surface: BrandValue::Fixed(BLACK),
        hero_text: BrandValue::Fixed(WHITE),
        hero_glow: BrandValue::Fixed(BLACK),
    },
};
