//! The brand: its color checked when the configuration is read, and its scale derived in `OKLCH`
//! (ADM-2.5, ADM-10.4, DSG-2.2, DSG-2.5).
//!
//! The brand color is one sRGB value written `#rrggbb` ([`BrandColor`]). Its scale
//! ([`brand_scale`]) takes the place of the blue scale; [`check_brand_color`] runs the tests of
//! DSG-2.5 in their order and refuses a color that fails one, naming the first that failed
//! and the nearest color that passes. The measures are taken in binary floating point: they
//! are not data (ENG-4.4), and every result is rounded to bytes or compared to a threshold.

mod color;
mod gamut;
mod names;
mod order;
mod scale;
mod themes;
mod vision;

pub use color::BrandColor;
pub use names::{BrandTest, Deep, Pair, Slot, Surface};
pub use scale::{BrandScale, STEPS, brand_scale};
pub use themes::Theme;
pub use vision::Vision;

use color::Oklch;
use gamut::to_srgb;
use order::first_failure;

/// The most whole degrees the hue of a refused brand is moved to find the nearest that passes.
const MOST_MOVE: u16 = 180;

/// A brand color refused by DSG-2.5: the first test it failed and the nearest color that
/// passes, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrandRefusal {
    /// The first test that failed.
    test: BrandTest,
    /// The nearest color that passes, or `None` when no hue passes.
    nearest: Option<BrandColor>,
}

impl BrandRefusal {
    /// The first test that failed.
    ///
    /// ```
    /// use ceyx_configuration::brand::{BrandColor, BrandTest, check_brand_color};
    ///
    /// let gray = BrandColor::new(0x80, 0x80, 0x80);
    /// assert_eq!(check_brand_color(gray).unwrap_err().test(), BrandTest::Chroma);
    /// ```
    #[must_use]
    pub const fn test(&self) -> BrandTest {
        self.test
    }

    /// The nearest color that passes: the brand with its hue moved by the fewest whole degrees
    /// (the lower hue on a tie), or `None` when no hue passes.
    ///
    /// ```
    /// use ceyx_configuration::brand::{BrandColor, check_brand_color};
    ///
    /// let green = check_brand_color(BrandColor::new(0x0b, 0x7a, 0x3b)).unwrap_err();
    /// assert_eq!(green.nearest(), Some(BrandColor::new(0x00, 0x76, 0x7f)));
    /// let gray = check_brand_color(BrandColor::new(0x80, 0x80, 0x80)).unwrap_err();
    /// assert_eq!(gray.nearest(), None);
    /// ```
    #[must_use]
    pub const fn nearest(&self) -> Option<BrandColor> {
        self.nearest
    }
}

/// Checks the brand color `color` by the tests of DSG-2.5.
///
/// ```
/// use ceyx_configuration::brand::{BrandColor, check_brand_color};
///
/// assert_eq!(check_brand_color(BrandColor::new(0x1f, 0x5f, 0xbf)), Ok(()));
/// let refusal = check_brand_color(BrandColor::new(0x0b, 0x7a, 0x3b)).unwrap_err();
/// assert_eq!(refusal.test().to_string(), "hue positive");
/// ```
///
/// # Errors
///
/// A [`BrandRefusal`] naming the first test that failed and the nearest color that passes.
pub fn check_brand_color(color: BrandColor) -> Result<(), BrandRefusal> {
    let brand = color.oklab().oklch();
    match first_failure(brand) {
        None => Ok(()),
        Some(test) => Err(BrandRefusal {
            test,
            nearest: nearest_passing(brand),
        }),
    }
}

/// The brand `brand` with its hue moved by the fewest whole degrees that passes, the lower hue
/// on a tie, brought inside sRGB and rounded; `None` when no hue passes. A moved hue is tested
/// on the scale derived from it before any rounding.
fn nearest_passing(brand: Oklch) -> Option<BrandColor> {
    (1..=MOST_MOVE).find_map(|degrees| {
        let degrees = f64::from(degrees);
        let lower = (brand.hue - degrees).rem_euclid(360.0);
        let higher = (brand.hue + degrees).rem_euclid(360.0);
        let (first, second) = if lower <= higher {
            (lower, higher)
        } else {
            (higher, lower)
        };
        [first, second]
            .into_iter()
            .map(|hue| Oklch { hue, ..brand })
            .find(|moved| first_failure(*moved).is_none())
            .map(to_srgb)
    })
}
