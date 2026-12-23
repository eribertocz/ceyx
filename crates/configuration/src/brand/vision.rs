//! The measures the tests of the brand take: the contrast of WCAG 2.2 (DSG-2.1) and the `OKLab`
//! distance under normal vision and under the protan and deutan simulations of DSG-3.2
//! (Machado, Oliveira and Fernandes 2009, severity 1.0, applied in linear RGB).

use std::fmt;

use super::color::{BrandColor, Oklab};

/// A vision the distances of DSG-2.5 are measured under, in the order the tests run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vision {
    /// Normal vision.
    Normal,
    /// Simulated protan vision, severity 1.0.
    Protan,
    /// Simulated deutan vision, severity 1.0.
    Deutan,
}

/// The protan simulation at severity 1.0, on linear red, green and blue.
const PROTAN: [[f64; 3]; 3] = [
    [0.152_286, 1.052_583, -0.204_868],
    [0.114_503, 0.786_281, 0.099_216],
    [-0.003_882, -0.048_116, 1.051_998],
];

/// The deutan simulation at severity 1.0, on linear red, green and blue.
const DEUTAN: [[f64; 3]; 3] = [
    [0.367_322, 0.860_646, -0.227_968],
    [0.280_085, 0.672_501, 0.047_413],
    [-0.011_820, 0.042_940, 0.968_881],
];

impl Vision {
    /// The three visions, in the order the tests run.
    pub(super) const ALL: [Self; 3] = [Self::Normal, Self::Protan, Self::Deutan];

    /// The name of the vision in the name of a test.
    ///
    /// ```
    /// use ceyx_configuration::brand::Vision;
    ///
    /// assert_eq!(Vision::Deutan.as_str(), "deutan");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Protan => "protan",
            Self::Deutan => "deutan",
        }
    }

    /// The least distance (× 100) `action` keeps from a state color under this vision.
    pub(super) const fn least_distance(self) -> f64 {
        match self {
            Self::Normal => 10.0,
            Self::Protan | Self::Deutan => 5.0,
        }
    }

    /// The `OKLab` distance (× 100) between `first` and `second` seen under this vision.
    pub(super) fn distance(self, first: BrandColor, second: BrandColor) -> f64 {
        100.0 * self.seen(first).distance(self.seen(second))
    }

    /// `color` in `OKLab` as this vision sees it.
    fn seen(self, color: BrandColor) -> Oklab {
        let linear = color.linear();
        let simulated = match self {
            Self::Normal => linear,
            Self::Protan => apply(&PROTAN, linear),
            Self::Deutan => apply(&DEUTAN, linear),
        };
        Oklab::from_linear(simulated)
    }
}

impl fmt::Display for Vision {
    /// Writes the name of the vision.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The matrix `matrix` applied to `linear`.
fn apply(matrix: &[[f64; 3]; 3], linear: [f64; 3]) -> [f64; 3] {
    matrix.map(|row| row[0] * linear[0] + row[1] * linear[1] + row[2] * linear[2])
}

/// The contrast of `first` and `second` by the formula of WCAG 2.2.
pub(super) fn contrast(first: BrandColor, second: BrandColor) -> f64 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// The relative luminance of `color`.
fn luminance(color: BrandColor) -> f64 {
    let [red, green, blue] = color.linear();
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}
