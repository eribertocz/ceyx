//! Bringing a color of `OKLCH` inside sRGB by the gamut mapping of CSS Color Module Level 4: its
//! binary search on chroma (DSG-2.5).

use super::color::{BrandColor, Oklab, Oklch, to_linear};

/// The `OKLab` distance under which a clipped color stands for the searched one.
const JUST_NOTICEABLE: f64 = 0.02;

/// The tolerance of the search.
const TOLERANCE: f64 = 0.0001;

/// `color` brought inside sRGB and each channel rounded to the nearest of its 256 levels.
pub(super) fn to_srgb(color: Oklch) -> BrandColor {
    BrandColor::rounded(map(color))
}

/// `color` brought inside sRGB, as fractions from 0 to 1.
fn map(color: Oklch) -> [f64; 3] {
    if color.lightness >= 1.0 {
        return [1.0; 3];
    }
    if color.lightness <= 0.0 {
        return [0.0; 3];
    }
    let origin = color.oklab().encoded();
    if inside(origin) {
        return origin;
    }
    if clipped_distance(color) < JUST_NOTICEABLE {
        return clip(origin);
    }
    let (mut lowest, mut highest) = (0.0, color.chroma);
    let mut lowest_inside = true;
    let mut current = origin;
    while highest - lowest > TOLERANCE {
        let chroma = f64::midpoint(lowest, highest);
        let searched = color.with_chroma(chroma);
        current = searched.oklab().encoded();
        if lowest_inside && inside(current) {
            lowest = chroma;
            continue;
        }
        let distance = clipped_distance(searched);
        if distance < JUST_NOTICEABLE {
            if JUST_NOTICEABLE - distance < TOLERANCE {
                return clip(current);
            }
            lowest_inside = false;
            lowest = chroma;
        } else {
            highest = chroma;
        }
    }
    clip(current)
}

/// Whether every channel of `fractions` is from 0 to 1.
fn inside(fractions: [f64; 3]) -> bool {
    fractions
        .iter()
        .all(|fraction| (0.0..=1.0).contains(fraction))
}

/// `fractions` with each channel brought inside 0 to 1.
fn clip(fractions: [f64; 3]) -> [f64; 3] {
    fractions.map(|fraction| fraction.clamp(0.0, 1.0))
}

/// The `OKLab` distance between `color` and its sRGB fractions clipped.
fn clipped_distance(color: Oklch) -> f64 {
    let clipped = clip(color.oklab().encoded());
    Oklab::from_linear(clipped.map(to_linear)).distance(color.oklab())
}
