//! The tests of DSG-2.5 run in their order on a color of `OKLCH`, before any rounding of it,
//! giving the first that fails.

use super::color::{BrandColor, Oklch};
use super::names::{BrandTest, Deep, Pair, Slot, Surface};
use super::scale::{BrandScale, scale_of};
use super::themes::{Theme, ThemeValues};
use super::vision::{Vision, contrast};

/// The least chroma of a brand.
const LEAST_CHROMA: f64 = 0.03;

/// The largest difference of hue, in degrees, that is within the hue of a slot.
const NEAREST_HUE: f64 = 30.0;

/// The first test of DSG-2.5 that the brand `color` fails, or `None` when it passes them all.
pub(super) fn first_failure(color: Oklch) -> Option<BrandTest> {
    if color.chroma < LEAST_CHROMA {
        return Some(BrandTest::Chroma);
    }
    if let Some(slot) = Slot::ALL
        .into_iter()
        .find(|slot| hue_difference(color.hue, slot.hue()) <= NEAREST_HUE)
    {
        return Some(BrandTest::Hue(slot));
    }
    let scale = scale_of(color);
    Theme::ALL
        .into_iter()
        .find_map(|theme| failure_in(theme, &scale))
}

/// The difference between the hues `first` and `second`, in degrees from 0 to 180.
fn hue_difference(first: f64, second: f64) -> f64 {
    let difference = (first - second).rem_euclid(360.0);
    difference.min(360.0 - difference)
}

/// The first test of the theme `theme` that the brand scale `scale` fails: its pairs, then
/// its distances.
fn failure_in(theme: Theme, scale: &BrandScale) -> Option<BrandTest> {
    let values = theme.values();
    let failed_pair = pairs()
        .into_iter()
        .find(|pair| {
            let (foreground, background) = colors_of(*pair, values, scale);
            contrast(foreground, background) < least_contrast(theme, *pair)
        })
        .map(|pair| BrandTest::Contrast { theme, pair });
    failed_pair.or_else(|| {
        let action = values.action(scale);
        Vision::ALL.into_iter().find_map(|vision| {
            Slot::ALL
                .into_iter()
                .find(|slot| {
                    vision.distance(action, values.states[slot.index()]) < vision.least_distance()
                })
                .map(|slot| BrandTest::Distance {
                    theme,
                    vision,
                    slot,
                })
        })
    })
}

/// The texts of the bar and of the hero, each with a color behind it, in the order DSG-12.1
/// gives them: first each pair of roles, then the ends of the gradients and the item chosen.
const ON_DEEP: [(Deep, Deep); 6] = [
    (Deep::BarText, Deep::BarSurface),
    (Deep::BarSelectedText, Deep::BarSelectedSurface),
    (Deep::HeroText, Deep::HeroSurface),
    (Deep::BarText, Deep::BarGlow),
    (Deep::BarSelectedText, Deep::BarSurface),
    (Deep::HeroText, Deep::HeroGlow),
];

/// The pairs of DSG-2.4 that use the brand values, in the order DSG-2.4 lists them, then those of
/// DSG-12.1.
fn pairs() -> Vec<Pair> {
    let mut pairs: Vec<Pair> = Surface::ALL.into_iter().map(Pair::ActionOn).collect();
    pairs.extend(Surface::ALL.into_iter().map(Pair::FocusOn));
    pairs.extend([
        Pair::TextOnSelection,
        Pair::TextMutedOnSelection,
        Pair::FocusOnSelection,
        Pair::TextOnActionOnAction,
        Pair::ChipFilter,
    ]);
    pairs.extend(ON_DEEP.map(|(text, behind)| Pair::OnDeep { text, behind }));
    pairs.push(Pair::ActionOnSelection);
    pairs
}

/// The foreground and the background of `pair` in the theme of `values` with `scale`.
fn colors_of(pair: Pair, values: &ThemeValues, scale: &BrandScale) -> (BrandColor, BrandColor) {
    let action = values.action(scale);
    let selection = values.selection(scale);
    match pair {
        Pair::ActionOn(surface) | Pair::FocusOn(surface) => {
            (action, values.surfaces[surface.index()])
        }
        Pair::TextOnSelection => (values.text, selection),
        Pair::TextMutedOnSelection => (values.text_muted, selection),
        Pair::FocusOnSelection | Pair::ActionOnSelection => (action, selection),
        Pair::TextOnActionOnAction => (values.text_on_action, action),
        Pair::ChipFilter => values.chip_filter(scale),
        Pair::OnDeep { text, behind } => (values.deep(text, scale), values.deep(behind, scale)),
    }
}

/// The least contrast of `pair` in `theme`: text 4.5:1 and marks 3:1, or 7:1 and 4.5:1 in
/// high contrast (DSG-2.1, DSG-1.5).
fn least_contrast(theme: Theme, pair: Pair) -> f64 {
    match (theme.is_high_contrast(), pair.is_mark()) {
        (false, false) | (true, true) => 4.5,
        (false, true) => 3.0,
        (true, false) => 7.0,
    }
}
