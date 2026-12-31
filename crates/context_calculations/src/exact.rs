//! Exact decimals and the one rule of their arithmetic (ENG-4.5).

use std::cmp::Ordering;

use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::generated::{Decimal, PanelResultCalculatedValueNotComputed as NotComputed};

use crate::wide::Wide;

/// The most digits of a decimal.
const MOST_DIGITS: u32 = 38;

/// The first magnitude with more than [`MOST_DIGITS`] digits.
const TOO_LARGE: u128 = 10_u128.pow(MOST_DIGITS);

/// The digits a division has after those of its inputs.
const MORE_DIGITS_OF_A_DIVISION: u32 = 6;

/// The largest scale of a decimal (CON-10.15).
const LARGEST_SCALE: u32 = 76;

/// A decimal: `magnitude` divided by ten to the power `scale`, below zero when it is `negative`. It
/// has no `Debug`, so no value of a result is ever printed by it (ENG-3.10).
#[derive(Clone, Copy)]
pub(crate) struct Exact {
    /// Whether it is below zero; never for zero.
    negative: bool,
    /// Its digits, without the point.
    magnitude: u128,
    /// How many of its digits are after the point.
    scale: u32,
}

impl Exact {
    /// The decimal `text` writes; `None` when it is not one, or it has more digits than a value of
    /// Accipiter.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let decimal = Decimal::parse(text)?;
        let (negative, digits) = decimal
            .as_str()
            .strip_prefix('-')
            .map_or((false, decimal.as_str()), |digits| (true, digits));
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let scale = u32::try_from(fraction.len()).ok()?;
        let magnitude = [whole, fraction].concat().parse().ok()?;
        (scale <= LARGEST_SCALE).then_some(Self {
            negative: negative && magnitude != 0,
            magnitude,
            scale,
        })
    }

    /// The decimal of a cell of a column of integers or of decimals; `None` when it holds another
    /// form.
    pub(crate) fn of(value: &AccipiterValue) -> Option<Self> {
        match value {
            AccipiterValue::Text(text) => Self::read(text),
            // An integer of at most 2^53 − 1, which its number holds and writes exactly (CON-1.27).
            AccipiterValue::Number(number) => {
                let mut text = String::new();
                number.write(&mut text);
                Self::read(&text)
            }
            _ => None,
        }
    }

    /// This value minus `base`, at the larger of their scales.
    pub(crate) fn difference(self, base: Self) -> Result<Decimal, NotComputed> {
        let scale = self.scale.max(base.scale);
        let (negative, magnitude) = self.minus(base, scale);
        let fits = magnitude.narrow().filter(|digits| *digits < TOO_LARGE);
        written(negative, fits.ok_or(NotComputed::Overflow)?, scale)
    }

    /// The difference between this value and `base`, as a percentage of `base`.
    pub(crate) fn percentage_difference(self, base: Self) -> Result<Decimal, NotComputed> {
        let scale = self.scale.max(base.scale);
        let (negative, difference) = self.minus(base, scale);
        percentage(negative, difference, base, scale)
    }

    /// This value as a percentage of `whole`.
    pub(crate) fn percentage_of(self, whole: Self) -> Result<Decimal, NotComputed> {
        let scale = self.scale.max(whole.scale);
        percentage(self.negative, self.at(scale), whole, scale)
    }

    /// The digits of this value with `scale` of them after the point, a scale that is not smaller
    /// than its own.
    fn at(self, scale: u32) -> Wide {
        Wide::new(self.magnitude).times_power_of_ten(scale - self.scale)
    }

    /// Whether this value minus `other` is below zero, and its digits at `scale`.
    fn minus(self, other: Self, scale: u32) -> (bool, Wide) {
        let (one, two) = (self.at(scale), other.at(scale));
        if self.negative != other.negative {
            (self.negative, one.plus(two))
        } else if one >= two {
            (self.negative && one != two, one.minus(two))
        } else {
            (!self.negative, two.minus(one))
        }
    }
}

impl PartialEq for Exact {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Exact {}

impl PartialOrd for Exact {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Exact {
    fn cmp(&self, other: &Self) -> Ordering {
        let scale = self.scale.max(other.scale);
        let (one, two) = (self.at(scale), other.at(scale));
        match (self.negative, other.negative) {
            (false, false) => one.cmp(&two),
            (true, true) => two.cmp(&one),
            (negative, _) => {
                if negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
        }
    }
}

/// `part`, whose digits are at `scale`, as a percentage of `whole`.
fn percentage(
    negative: bool,
    part: Wide,
    whole: Exact,
    scale: u32,
) -> Result<Decimal, NotComputed> {
    if whole.magnitude == 0 {
        return Err(NotComputed::NoBasis);
    }
    if whole.negative {
        return Err(NotComputed::NegativeBase);
    }
    // Both at one scale, so that the quotient of the digits is that of the values.
    let (dividend, divisor) = (part.times(100), whole.at(scale));
    (scale..=scale + MORE_DIGITS_OF_A_DIVISION)
        .rev()
        .find_map(|kept| Some((quotient(dividend, divisor, kept)?, kept)))
        .map_or(Err(NotComputed::Overflow), |(digits, kept)| {
            written(negative, digits, kept)
        })
}

/// The digits of `dividend` divided by `divisor`, `scale` of them after the point, rounded half to
/// even; `None` when they are more than [`MOST_DIGITS`].
fn quotient(dividend: Wide, divisor: Wide, scale: u32) -> Option<u128> {
    let mut before_the_point = 0;
    let mut place = divisor;
    while place.times(10) <= dividend {
        place = place.times(10);
        before_the_point += 1;
        if before_the_point + scale >= MOST_DIGITS {
            return None;
        }
    }
    let mut digits: u128 = 0;
    let mut rest = dividend;
    for _ in 0..=before_the_point + scale {
        digits *= 10;
        while rest >= place {
            rest = rest.minus(place);
            digits += 1;
        }
        rest = rest.times(10);
    }
    // `rest` was multiplied by ten once more than the last digit needs.
    let is_up = match rest.cmp(&place.times(5)) {
        Ordering::Less => false,
        Ordering::Equal => digits % 2 == 1,
        Ordering::Greater => true,
    };
    let rounded = digits + u128::from(is_up);
    (rounded < TOO_LARGE).then_some(rounded)
}

/// The decimal of `digits`, `scale` of them after the point.
fn written(negative: bool, digits: u128, scale: u32) -> Result<Decimal, NotComputed> {
    let after = usize::try_from(scale).unwrap_or(usize::MAX);
    let mut text = format!("{digits:0>width$}", width = after + 1);
    if after > 0 {
        text.insert(text.len() - after, '.');
    }
    if negative && digits != 0 {
        text.insert(0, '-');
    }
    Decimal::parse(&text).ok_or(NotComputed::Overflow)
}
