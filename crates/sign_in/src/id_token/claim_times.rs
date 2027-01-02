//! The times of an ID token, `exp`, `iat` and `nbf`: JSON numbers, with or without a fraction,
//! compared exactly with an instant (SGN-3.15).

use std::cmp::Ordering;

use ceyx_contracts::document::{AccipiterValue, Node};

use super::claims::{Claim, Claims};

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: u128 = 1_000_000_000;

/// The bits of the fraction of a binary64 value.
const FRACTION_BITS: u32 = 52;

/// The mask of the fraction of a binary64 value.
const FRACTION_MASK: u64 = (1 << FRACTION_BITS) - 1;

/// The mask of the exponent of a binary64 value, once shifted.
const EXPONENT_MASK: u64 = 0x7ff;

/// The bias of the exponent of a binary64 value, with the bits of the fraction.
const EXPONENT_BIAS: i32 = 1075;

/// A number of seconds as the JSON number of a claim holds it, exactly.
#[derive(Clone, Copy)]
pub(crate) enum Seconds {
    /// A safe integer.
    Integer(i64),
    /// A binary64 value, finite, as read from JSON.
    Binary(f64),
}

impl Seconds {
    /// These seconds in whole nanoseconds, rounded toward zero; `None` when they are more than any
    /// instant.
    pub(crate) fn whole_nanoseconds(self) -> Option<i128> {
        let (is_negative, magnitude) = match self {
            Self::Integer(seconds) => (seconds < 0, Magnitude::of_integer(seconds)),
            Self::Binary(seconds) => (seconds.is_sign_negative(), Magnitude::of_binary(seconds)),
        };
        let shift = magnitude.binary_exponent.unsigned_abs();
        let whole = if magnitude.binary_exponent < 0 {
            magnitude.significand.checked_shr(shift).unwrap_or_default()
        } else if shift < magnitude.significand.leading_zeros() {
            magnitude.significand << shift
        } else {
            return None;
        };
        let whole = i128::try_from(whole).ok()?;
        Some(if is_negative { -whole } else { whole })
    }

    /// How these seconds, in nanoseconds, compare with `nanoseconds`, exactly.
    pub(crate) fn compare_with_nanoseconds(self, nanoseconds: i128) -> Ordering {
        let (negative, magnitude) = match self {
            Self::Integer(seconds) => (seconds < 0, Magnitude::of_integer(seconds)),
            Self::Binary(seconds) => (seconds.is_sign_negative(), Magnitude::of_binary(seconds)),
        };
        let other = Magnitude {
            significand: nanoseconds.unsigned_abs(),
            binary_exponent: 0,
        };
        let other_negative = nanoseconds < 0;
        match (magnitude.is_zero(), other.is_zero()) {
            (true, true) => return Ordering::Equal,
            (true, false) => {
                return if other_negative {
                    Ordering::Greater
                } else {
                    Ordering::Less
                };
            }
            (false, true) => {
                return if negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
            (false, false) => {}
        }
        match (negative, other_negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => magnitude.compare(other),
            (true, true) => other.compare(magnitude),
        }
    }
}

/// A magnitude of nanoseconds: `significand` times 2 to the power `binary_exponent`.
#[derive(Clone, Copy)]
struct Magnitude {
    /// The significand.
    significand: u128,
    /// The power of two.
    binary_exponent: i32,
}

impl Magnitude {
    /// The magnitude of `seconds` seconds, in nanoseconds.
    fn of_integer(seconds: i64) -> Self {
        Self {
            significand: u128::from(seconds.unsigned_abs()) * NANOSECONDS_PER_SECOND,
            binary_exponent: 0,
        }
    }

    /// The magnitude of the binary64 value `seconds`, in nanoseconds: its significand, below
    /// 2^53, times 10^9 stays below 2^83.
    fn of_binary(seconds: f64) -> Self {
        let bits = seconds.to_bits();
        let fraction = bits & FRACTION_MASK;
        let biased = i32::try_from((bits >> FRACTION_BITS) & EXPONENT_MASK).unwrap_or_default();
        let (significand, binary_exponent) = if biased == 0 {
            (fraction, 1 - EXPONENT_BIAS)
        } else {
            (fraction | (1 << FRACTION_BITS), biased - EXPONENT_BIAS)
        };
        Self {
            significand: u128::from(significand) * NANOSECONDS_PER_SECOND,
            binary_exponent,
        }
    }

    /// Whether the magnitude is zero.
    const fn is_zero(self) -> bool {
        self.significand == 0
    }

    /// How this magnitude compares with `other`, both not zero.
    fn compare(self, other: Self) -> Ordering {
        let shift = self.binary_exponent - other.binary_exponent;
        let distance = shift.unsigned_abs();
        if shift >= 0 {
            shifted_compare(self.significand, distance, other.significand)
        } else {
            shifted_compare(other.significand, distance, self.significand).reverse()
        }
    }
}

/// How `significand` times 2^`shift` compares with `other`, `significand` not zero: when the
/// shift leaves `u128`, the product is above every `u128`.
fn shifted_compare(significand: u128, shift: u32, other: u128) -> Ordering {
    if shift >= significand.leading_zeros() {
        Ordering::Greater
    } else {
        (significand << shift).cmp(&other)
    }
}

/// The seconds of the claim `name`: a JSON number, with or without a fraction (SGN-3.15).
pub(crate) fn seconds_of(claims: &Claims, name: &str) -> Claim<Seconds> {
    match claims.get(name) {
        None => Claim::Absent,
        Some(Node::Integer(seconds)) => Claim::Present(Seconds::Integer(seconds.get())),
        Some(Node::Value(AccipiterValue::Number(seconds))) => {
            Claim::Present(Seconds::Binary(seconds.get()))
        }
        Some(_) => Claim::Other,
    }
}
