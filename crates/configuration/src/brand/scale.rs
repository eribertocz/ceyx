//! The nine steps of the brand scale derived from the brand color in `OKLCH` (DSG-2.5).

use super::color::{BrandColor, Oklch};
use super::gamut::to_srgb;

/// The number of steps of the brand scale.
pub const STEPS: usize = 9;

/// The lightness of each step: that of the blue scale.
const LIGHTNESS: [f64; STEPS] = [
    0.955, 0.906, 0.822, 0.721, 0.621, 0.515, 0.422, 0.358, 0.303,
];

/// The chroma of each step for a brand of chroma [`REFERENCE_CHROMA`].
const CHROMA: [f64; STEPS] = [
    0.018, 0.039, 0.075, 0.119, 0.158, 0.175, 0.142, 0.117, 0.093,
];

/// The chroma the steps of [`CHROMA`] are written for.
const REFERENCE_CHROMA: f64 = 0.175;

/// The most the chroma of the steps is multiplied by.
const MOST_FACTOR: f64 = 1.25;

/// The brand scale, light to dark: it takes the place of the blue scale step for step.
pub type BrandScale = [BrandColor; STEPS];

/// The scale of the brand color `color` (DSG-2.5): the lightness of the blue scale, the hue of
/// `color`, and chroma multiplied by the chroma of `color` ÷ 0.175 (at most 1.25), each step
/// brought inside sRGB and rounded. Same color, same bytes.
///
/// ```
/// use ceyx_configuration::brand::{BrandColor, STEPS, brand_scale};
///
/// let scale = brand_scale(BrandColor::new(0x1f, 0x5f, 0xbf));
/// assert_eq!(scale[0].to_string(), "#e9f1fc");
/// assert_eq!(scale[STEPS - 1].to_string(), "#102d59");
/// ```
#[must_use]
pub fn brand_scale(color: BrandColor) -> BrandScale {
    scale_of(color.oklab().oklch())
}

/// The scale of the color `color` of `OKLCH`, before any rounding of `color`.
pub(super) fn scale_of(color: Oklch) -> BrandScale {
    let factor = (color.chroma / REFERENCE_CHROMA).min(MOST_FACTOR);
    let mut steps = [BrandColor::new(0, 0, 0); STEPS];
    for ((step, lightness), chroma) in steps.iter_mut().zip(LIGHTNESS).zip(CHROMA) {
        *step = to_srgb(Oklch {
            lightness,
            chroma: chroma * factor,
            hue: color.hue,
        });
    }
    steps
}
