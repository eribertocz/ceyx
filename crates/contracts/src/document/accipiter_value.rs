//! The values of Accipiter (CON-1.27): a value kept with its form, its numbers written in the
//! form of RFC 8785, and the places of a contract marked to hold them.

use std::fmt::Write as _;

/// The largest exponent, in scientific notation, written with plain digits (RFC 8785,
/// 3.2.2.3, the ECMAScript `Number.prototype.toString` form).
const LARGEST_PLAIN_EXPONENT: i32 = 20;

/// The smallest exponent, in scientific notation, written with plain digits.
const SMALLEST_PLAIN_EXPONENT: i32 = -6;

/// A number of a value of Accipiter: an IEEE 754 binary64 value, finite, as read from JSON
/// (CON-1.27). This crate never computes with it (CON-10.6); it is only written.
///
/// Two numbers are equal when their binary64 representations are identical.
#[derive(Clone, Copy, Debug)]
pub struct AccipiterNumber(f64);

impl AccipiterNumber {
    /// The number `value`, or `None` when it is not finite: JSON holds no NaN and no infinity.
    ///
    /// ```
    /// use ceyx_contracts::document::AccipiterNumber;
    ///
    /// assert!(AccipiterNumber::new(0.5).is_some());
    /// assert!(AccipiterNumber::new(f64::NAN).is_none());
    /// assert!(AccipiterNumber::new(f64::INFINITY).is_none());
    /// ```
    #[must_use]
    pub const fn new(value: f64) -> Option<Self> {
        if value.is_finite() {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The nearest binary64 value of the integer `value`, which is always finite (CON-1.27).
    #[expect(
        clippy::cast_precision_loss,
        reason = "an integer is read as the nearest binary64 value, as CON-1.27 says"
    )]
    pub(super) const fn nearest_to_signed(value: i64) -> Self {
        Self(value as f64)
    }

    /// The nearest binary64 value of the integer `value`, which is always finite (CON-1.27).
    #[expect(
        clippy::cast_precision_loss,
        reason = "an integer is read as the nearest binary64 value, as CON-1.27 says"
    )]
    pub(super) const fn nearest_to_unsigned(value: u64) -> Self {
        Self(value as f64)
    }

    /// The binary64 value.
    ///
    /// ```
    /// use ceyx_contracts::document::AccipiterNumber;
    ///
    /// assert_eq!(AccipiterNumber::new(2.5).unwrap().get(), 2.5);
    /// ```
    #[must_use]
    pub const fn get(self) -> f64 {
        self.0
    }

    /// Writes the number at the end of `out` in the form of RFC 8785, section 3.2.2.3: `0` for
    /// both zeros; otherwise the shortest digits that read back to the same value, the closest
    /// of them and the one whose last digit is even on a tie, as plain digits for an exponent
    /// from −6 to 20 and as `<digits>e<sign><exponent>` otherwise.
    ///
    /// ```
    /// use ceyx_contracts::document::AccipiterNumber;
    ///
    /// let mut out = String::new();
    /// AccipiterNumber::new(1e21).unwrap().write(&mut out);
    /// out.push(' ');
    /// AccipiterNumber::new(-0.0).unwrap().write(&mut out);
    /// out.push(' ');
    /// AccipiterNumber::new(0.000_001).unwrap().write(&mut out);
    /// assert_eq!(out, "1e+21 0 0.000001");
    /// ```
    pub fn write(self, out: &mut String) {
        let magnitude = self.0.abs();
        let (shortest, exponent) = scientific_digits(&format!("{magnitude:e}"));
        if shortest == "0" {
            out.push('0');
            return;
        }
        let digits = closest_of_same_count(magnitude, shortest, exponent);
        if self.0.is_sign_negative() {
            out.push('-');
        }
        if (SMALLEST_PLAIN_EXPONENT..=LARGEST_PLAIN_EXPONENT).contains(&exponent) {
            write_plain(out, &digits, exponent);
        } else {
            write_exponential(out, &digits, exponent);
        }
    }
}

impl PartialEq for AccipiterNumber {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

impl Eq for AccipiterNumber {}

/// The digits of `scientific`, a magnitude in the scientific form of the standard library, and
/// the power of ten of the first one.
fn scientific_digits(scientific: &str) -> (String, i32) {
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific, "0"));
    let digits = mantissa.chars().filter(char::is_ascii_digit).collect();
    (digits, exponent.parse().unwrap_or_default())
}

/// Of the texts of as many digits as `shortest` that read back to `magnitude`, the closest to
/// it, the one whose last digit is even when two are equally close (RFC 8785, 3.2.2.3; ECMAScript
/// `Number::toString`). The shortest digits of the standard library break such a tie upward;
/// its formatting with a precision is exact and breaks it toward the even digit.
fn closest_of_same_count(magnitude: f64, shortest: String, exponent: i32) -> String {
    let precision = shortest.len().saturating_sub(1);
    let (rounded, rounded_exponent) = scientific_digits(&format!("{magnitude:.precision$e}"));
    if rounded == shortest || rounded_exponent != exponent {
        return shortest;
    }
    let (first, rest) = rounded.split_at(rounded.len().min(1));
    let reads_back = format!("{first}.{rest}e{exponent}")
        .parse::<f64>()
        .is_ok_and(|read| read.to_bits() == magnitude.to_bits());
    if reads_back { rounded } else { shortest }
}

/// Writes `digits`, whose first digit is at the power of ten `exponent`, as plain digits.
fn write_plain(out: &mut String, digits: &str, exponent: i32) {
    let integer_digits = usize::try_from(exponent.saturating_add(1)).unwrap_or(0);
    if integer_digits == 0 {
        out.push_str("0.");
        let zeros = usize::try_from(exponent.saturating_neg().saturating_sub(1)).unwrap_or(0);
        out.extend(std::iter::repeat_n('0', zeros));
        out.push_str(digits);
    } else if integer_digits >= digits.len() {
        out.push_str(digits);
        out.extend(std::iter::repeat_n('0', integer_digits - digits.len()));
    } else {
        let (integer, fraction) = digits.split_at(integer_digits);
        out.push_str(integer);
        out.push('.');
        out.push_str(fraction);
    }
}

/// Writes `digits`, whose first digit is at the power of ten `exponent`, as
/// `<digit>[.<digits>]e<sign><exponent>`.
fn write_exponential(out: &mut String, digits: &str, exponent: i32) {
    let (first, rest) = digits.split_at(digits.len().min(1));
    out.push_str(first);
    if !rest.is_empty() {
        out.push('.');
        out.push_str(rest);
    }
    let sign = if exponent < 0 { '-' } else { '+' };
    // Writing to a `String` cannot fail.
    let _ = write!(out, "e{sign}{}", exponent.unsigned_abs());
}

/// A value of Accipiter (CON-1.27), kept with its form: one variant per kind of JSON value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccipiterValue {
    /// `null`.
    Null,
    /// `true` or `false`.
    Boolean(bool),
    /// A number.
    Number(AccipiterNumber),
    /// A string.
    Text(String),
    /// A list, in its order.
    List(Vec<AccipiterValue>),
    /// An object, its properties in document order, each name once.
    Object(Vec<(String, AccipiterValue)>),
}

/// The places of a contract marked by `x-ceyx-values` (CON-1.26, CON-1.27), as the generator
/// writes them for a schema that holds the keyword, in the form of the schema.
#[derive(Debug)]
pub struct MarkedPlaces {
    /// Whether the value here is marked.
    pub marked: bool,
    /// The places inside each named property.
    pub properties: &'static [(&'static str, &'static MarkedPlaces)],
    /// The places inside each item of a list.
    pub items: Option<&'static MarkedPlaces>,
    /// The places inside each entry of a map, a property its `properties` do not name.
    pub entries: Option<&'static MarkedPlaces>,
    /// The places of the schemas that apply to the same value: the alternatives of `oneOf` and
    /// the `$ref` of a `then` or an `else`.
    pub also: &'static [&'static MarkedPlaces],
}

/// The marked places that apply to one value, inside a document.
#[derive(Debug, Default)]
pub(super) struct Cursor(Vec<&'static MarkedPlaces>);

impl Cursor {
    /// The places of a whole document, `root`, or none.
    pub(super) fn of(root: Option<&'static MarkedPlaces>) -> Self {
        let mut cursor = Self::default();
        if let Some(places) = root {
            cursor.add(places);
        }
        cursor
    }

    /// Adds `places` and those that apply to the same value, each once.
    fn add(&mut self, places: &'static MarkedPlaces) {
        if self.0.iter().any(|known| std::ptr::eq(*known, places)) {
            return;
        }
        self.0.push(places);
        for other in places.also {
            self.add(other);
        }
    }

    /// Whether no place inside this value is marked.
    pub(super) const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether this value is marked.
    pub(super) fn is_marked(&self) -> bool {
        self.0.iter().any(|places| places.marked)
    }

    /// The places of the property `name` of this value.
    pub(super) fn property(&self, name: &str) -> Self {
        let mut inside = Self::default();
        for places in &self.0 {
            let named = places
                .properties
                .iter()
                .find_map(|(known, inner)| (*known == name).then_some(*inner));
            if let Some(inner) = named.or(places.entries) {
                inside.add(inner);
            }
        }
        inside
    }

    /// The places of an item of this value.
    pub(super) fn item(&self) -> Self {
        let mut inside = Self::default();
        for inner in self.0.iter().filter_map(|places| places.items) {
            inside.add(inner);
        }
        inside
    }
}
