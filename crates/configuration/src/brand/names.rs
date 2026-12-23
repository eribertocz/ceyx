//! The tests of DSG-2.5 and their names, written as DSG-2.5 writes them: `chroma`,
//! `hue <slot>`, `contrast <theme> <foreground> on <background>` and
//! `distance <theme> <vision> <slot>`.

use std::fmt;

use super::themes::Theme;
use super::vision::Vision;

/// A state color or the highlight that the brand keeps apart from, in the order the tests run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    /// `positive`.
    Positive,
    /// `negative`.
    Negative,
    /// `warning`.
    Warning,
    /// `highlight`.
    Highlight,
}

impl Slot {
    /// The four slots, in the order the tests run.
    pub(super) const ALL: [Self; 4] = [
        Self::Positive,
        Self::Negative,
        Self::Warning,
        Self::Highlight,
    ];

    /// The name of the slot.
    ///
    /// ```
    /// use ceyx_configuration::brand::Slot;
    ///
    /// assert_eq!(Slot::Highlight.as_str(), "highlight");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Warning => "warning",
            Self::Highlight => "highlight",
        }
    }

    /// The hue of the slot in degrees (DSG-2.5).
    pub(super) const fn hue(self) -> f64 {
        match self {
            Self::Positive => 151.0,
            Self::Negative => 27.0,
            Self::Warning => 71.0,
            Self::Highlight => 44.0,
        }
    }

    /// The index of the slot among the state colors of a theme.
    pub(super) const fn index(self) -> usize {
        match self {
            Self::Positive => 0,
            Self::Negative => 1,
            Self::Warning => 2,
            Self::Highlight => 3,
        }
    }
}

/// One of the four surfaces the brand values are tested on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    /// `surface-sunken`.
    Sunken,
    /// `surface`.
    Panel,
    /// `surface-raised-1`.
    RaisedOne,
    /// `surface-raised-2`.
    RaisedTwo,
}

impl Surface {
    /// The four surfaces, in their order in DSG-2.3.
    pub(super) const ALL: [Self; 4] = [Self::Sunken, Self::Panel, Self::RaisedOne, Self::RaisedTwo];

    /// The name of the semantic value.
    ///
    /// ```
    /// use ceyx_configuration::brand::Surface;
    ///
    /// assert_eq!(Surface::Panel.as_str(), "surface");
    /// assert_eq!(Surface::RaisedOne.as_str(), "surface-raised-1");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sunken => "surface-sunken",
            Self::Panel => "surface",
            Self::RaisedOne => "surface-raised-1",
            Self::RaisedTwo => "surface-raised-2",
        }
    }

    /// The index of the surface among the surfaces of a theme.
    pub(super) const fn index(self) -> usize {
        match self {
            Self::Sunken => 0,
            Self::Panel => 1,
            Self::RaisedOne => 2,
            Self::RaisedTwo => 3,
        }
    }
}

/// A pair of DSG-2.4 that uses a brand value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pair {
    /// `action` on a surface, of the kind text.
    ActionOn(Surface),
    /// `focus` on a surface, of the kind mark.
    FocusOn(Surface),
    /// `text` on `selection`, of the kind text.
    TextOnSelection,
    /// `text-muted` on `selection`, of the kind text.
    TextMutedOnSelection,
    /// `focus` on `selection`, of the kind mark.
    FocusOnSelection,
    /// `text-on-action` on `action`, of the kind text.
    TextOnActionOnAction,
    /// The text of `chip-filter` on its surface, of the kind text.
    ChipFilter,
}

impl Pair {
    /// The foreground and the background, as the name of the test writes them.
    const fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::ActionOn(surface) => ("action", surface.as_str()),
            Self::FocusOn(surface) => ("focus", surface.as_str()),
            Self::TextOnSelection => ("text", "selection"),
            Self::TextMutedOnSelection => ("text-muted", "selection"),
            Self::FocusOnSelection => ("focus", "selection"),
            Self::TextOnActionOnAction => ("text-on-action", "action"),
            Self::ChipFilter => ("chip-filter", "chip-filter"),
        }
    }

    /// Whether the pair is of the kind mark; otherwise it is of the kind text.
    pub(super) const fn is_mark(self) -> bool {
        matches!(self, Self::FocusOn(_) | Self::FocusOnSelection)
    }
}

/// A test of DSG-2.5 that a brand color fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BrandTest {
    /// `chroma`: the chroma is under 0.03.
    Chroma,
    /// `hue <slot>`: the hue is 30° or less from the hue of the slot.
    Hue(Slot),
    /// `contrast <theme> <foreground> on <background>`: a pair is under its contrast.
    Contrast {
        /// The theme.
        theme: Theme,
        /// The pair.
        pair: Pair,
    },
    /// `distance <theme> <vision> <slot>`: `action` is too near the slot.
    Distance {
        /// The theme.
        theme: Theme,
        /// The vision.
        vision: Vision,
        /// The slot.
        slot: Slot,
    },
}

impl fmt::Display for BrandTest {
    /// Writes the name of the test as DSG-2.5 writes it.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chroma => formatter.write_str("chroma"),
            Self::Hue(slot) => write!(formatter, "hue {}", slot.as_str()),
            Self::Contrast { theme, pair } => {
                let (foreground, background) = pair.names();
                write!(formatter, "contrast {theme} {foreground} on {background}")
            }
            Self::Distance {
                theme,
                vision,
                slot,
            } => write!(formatter, "distance {theme} {vision} {}", slot.as_str()),
        }
    }
}
