//! The form of a value of Accipiter for the type of its column (CON-1.27): the table of the types
//! in JSON of Accipiter's `contracts/result.md`, with the precisions CON-1.27 gives.

use super::convert::object;
use crate::document::patterns::{is_date, is_decimal, is_instant};
use crate::document::{AccipiterNumber, AccipiterValue, JsonPointer, Node};

/// The largest magnitude written as a number (Accipiter `contracts/result.md`): 2^53 − 1.
const LARGEST_NUMBER: f64 = 9_007_199_254_740_991.0;

/// The digits of [`LARGEST_NUMBER`]: an integer written as a string is over it.
const LARGEST_NUMBER_DIGITS: &str = "9007199254740991";

/// The values of a `float` that JSON has no number for.
const FLOAT_TEXTS: [&str; 3] = ["NaN", "Infinity", "-Infinity"];

/// The places of the hyphens of a UUID.
const UUID_HYPHENS: [usize; 4] = [8, 13, 18, 23];

/// The characters of a time to the microsecond, `HH:MM:SS.ffffff`.
const TIME_LENGTH: usize = 15;

/// The characters of an instant to the second, without its zone.
const SECONDS_LENGTH: usize = 19;

/// The form of the values of a column, one variant per type of Accipiter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CellForm {
    /// `true` or `false`.
    Boolean,
    /// A number, or a string of digits over 2^53 − 1.
    Integer,
    /// A string with `scale` digits after the point and at most `precision` in all.
    Decimal {
        /// The most digits.
        precision: usize,
        /// The digits after the point.
        scale: usize,
    },
    /// Any number, or one of three strings.
    Float,
    /// A string.
    Text,
    /// A string in base64 with padding.
    Binary,
    /// The 36 characters of a UUID in lower case.
    Uuid,
    /// A real day.
    Date,
    /// A time to the microsecond.
    Time,
    /// A real instant.
    Timestamp {
        /// The digits of its fraction: 0, 3, 6 or 9.
        fraction: usize,
        /// Whether it ends with `Z`.
        with_time_zone: bool,
    },
    /// An object of `months`, `days` and `nanoseconds`.
    Interval,
    /// A list whose elements have a form.
    List(Box<CellForm>),
}

impl CellForm {
    /// The form of the type that `node`, a column or the `element` of a list, describes; `None`
    /// when its parameters are not those of its type.
    pub(super) fn of(node: &Node) -> Option<Self> {
        let find = |name: &str| {
            let mut fields = object(node)?.iter();
            fields.find_map(|(field, value)| (field == name).then_some(value))
        };
        let count = |name: &str| match find(name)? {
            Node::Integer(integer) => usize::try_from(integer.get()).ok(),
            _ => None,
        };
        let text = |name: &str| match find(name)? {
            Node::Text(text) => Some(text.as_str()),
            _ => None,
        };
        Some(match text("type")? {
            "boolean" => Self::Boolean,
            "integer" => Self::Integer,
            "decimal" => Self::Decimal {
                precision: count("precision")?,
                scale: count("scale")?,
            },
            "float" => Self::Float,
            "text" => Self::Text,
            "binary" => Self::Binary,
            "uuid" => Self::Uuid,
            "date" => Self::Date,
            "time" => Self::Time,
            "timestamp" => Self::Timestamp {
                fraction: fraction_digits(text("precision")?)?,
                with_time_zone: find("with_time_zone")? == &Node::Boolean(true),
            },
            "interval" => Self::Interval,
            "list" => Self::List(Box::new(Self::of(find("element")?)?)),
            _ => return None,
        })
    }

    /// Whether `value`, which is not the `null` of a column, has this form.
    pub(super) fn accepts(&self, value: &AccipiterValue) -> bool {
        match (self, value) {
            (Self::Boolean, AccipiterValue::Boolean(_))
            | (Self::Float, AccipiterValue::Number(_))
            | (Self::Text, AccipiterValue::Text(_)) => true,
            (Self::Integer, AccipiterValue::Number(number)) => is_whole(*number),
            (Self::Integer, AccipiterValue::Text(text)) => is_large_integer(text),
            (Self::Decimal { precision, scale }, AccipiterValue::Text(text)) => {
                is_decimal_of(text, *precision, *scale)
            }
            (Self::Float, AccipiterValue::Text(text)) => FLOAT_TEXTS.contains(&text.as_str()),
            (Self::Binary, AccipiterValue::Text(text)) => is_base64(text),
            (Self::Uuid, AccipiterValue::Text(text)) => is_uuid(text),
            (Self::Date, AccipiterValue::Text(text)) => is_real_day(text),
            (Self::Time, AccipiterValue::Text(text)) => is_time(text),
            (
                Self::Timestamp {
                    fraction,
                    with_time_zone,
                },
                AccipiterValue::Text(text),
            ) => is_timestamp(text, *fraction, *with_time_zone),
            (Self::Interval, AccipiterValue::Object(fields)) => is_interval(fields),
            (Self::List(element), AccipiterValue::List(items)) => {
                items.iter().all(|item| element.accepts_element(item))
            }
            _ => false,
        }
    }

    /// Whether `value`, an element of a list, has this form or is `null`.
    fn accepts_element(&self, value: &AccipiterValue) -> bool {
        *value == AccipiterValue::Null || self.accepts(value)
    }

    /// The places of what does not have this form in `value`, which is at `place` and is not
    /// accepted: each element of a list, or the value itself.
    pub(super) fn refused_places(
        &self,
        value: &AccipiterValue,
        place: &JsonPointer,
    ) -> Vec<JsonPointer> {
        match (self, value) {
            (Self::List(element), AccipiterValue::List(items)) => items
                .iter()
                .enumerate()
                .filter(|(_, item)| !element.accepts_element(item))
                .flat_map(|(index, item)| element.refused_places(item, &place.index(index)))
                .collect(),
            _ => vec![place.clone()],
        }
    }
}

/// The digits of the fraction of a second of the precision `name`.
fn fraction_digits(name: &str) -> Option<usize> {
    match name {
        "s" => Some(0),
        "ms" => Some(3),
        "us" => Some(6),
        "ns" => Some(9),
        _ => None,
    }
}

/// Whether `number` has no fraction and is at most 2^53 − 1 in magnitude.
fn is_whole(number: AccipiterNumber) -> bool {
    number.get().fract() == 0.0 && number.get().abs() <= LARGEST_NUMBER
}

/// Whether `text` is an integer, without a leading zero, over 2^53 − 1 in magnitude.
fn is_large_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    is_decimal(text)
        && !text.contains('.')
        && (digits.len(), digits) > (LARGEST_NUMBER_DIGITS.len(), LARGEST_NUMBER_DIGITS)
}

/// Whether `text` is a decimal with exactly `scale` digits after the point, without a point for
/// 0, and at most `precision` digits; the `0` before the point of a value under 1 is no digit of it.
fn is_decimal_of(text: &str, precision: usize, scale: usize) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (integer, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let integer_digits = if integer == "0" { 0 } else { integer.len() };
    is_decimal(text) && fraction.len() == scale && integer_digits + scale <= precision
}

/// Whether `text` is base64 with padding (RFC 4648, section 4).
fn is_base64(text: &str) -> bool {
    let unpadded = text.trim_end_matches('=');
    text.len().is_multiple_of(4)
        && text.len() - unpadded.len() <= 2
        && unpadded
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/')
}

/// Whether `text` is the canonical text of a UUID, in lower case.
fn is_uuid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(place, byte)| {
            if UUID_HYPHENS.contains(&place) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

/// Whether `text` is a day `YYYY-MM-DD` that exists.
fn is_real_day(text: &str) -> bool {
    is_date(text) && {
        let number = |from: usize, to: usize| text[from..to].parse::<u32>().unwrap_or_default();
        number(8, 10) <= days_of(number(0, 4), number(5, 7))
    }
}

/// The days of the month `month` of `year`.
const fn days_of(year: u32, month: u32) -> u32 {
    let is_leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if is_leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Whether `text` is a time `HH:MM:SS.ffffff`: that of an instant of any day.
fn is_time(text: &str) -> bool {
    text.len() == TIME_LENGTH && is_instant(&format!("2000-01-01T{text}Z"))
}

/// Whether `text` is an instant of a real day with `fraction` digits after the second, and `Z`
/// exactly when it is `with_time_zone`.
fn is_timestamp(text: &str, fraction: usize, with_time_zone: bool) -> bool {
    let (instant, local) = if with_time_zone {
        (text.to_owned(), text.strip_suffix('Z').unwrap_or(text))
    } else {
        (format!("{text}Z"), text)
    };
    let length = SECONDS_LENGTH + if fraction == 0 { 0 } else { fraction + 1 };
    is_instant(&instant) && local.len() == length && is_real_day(&local[..10])
}

/// Whether `fields` are exactly those of an interval: whole `months` and `days`, and
/// `nanoseconds`, the string of a signed integer of 64 bits.
fn is_interval(fields: &[(String, AccipiterValue)]) -> bool {
    fields.len() == 3
        && fields.iter().all(|(name, value)| match value {
            AccipiterValue::Number(number) => {
                matches!(name.as_str(), "months" | "days") && is_whole(*number)
            }
            AccipiterValue::Text(text) => {
                // Its one form: no `+`, no leading zero and no `-0`.
                let is_written_so = |number: i64| number.to_string() == *text;
                name == "nanoseconds" && text.parse().is_ok_and(is_written_so)
            }
            _ => false,
        })
}
