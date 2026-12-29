//! A value of a result, as JSON writes it and as the fingerprint encodes it.

use std::fmt::Write as _;

use crate::column::DECIMAL_SCALE;
use crate::dates;

/// A value of a result.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    /// No value.
    Null,
    /// A text.
    Text(String),
    /// An integer of at most 53 bits, which JSON writes as a number.
    Integer(i64),
    /// A decimal with two digits after the point, as the number of its hundredths.
    Decimal(i64),
    /// A float.
    Float(f64),
    /// A day, as the days since 1970-01-01.
    Date(i32),
}

impl Cell {
    /// Writes the value at the end of `out` as `accipiter.result` does.
    pub fn write_json(&self, out: &mut String) {
        // Writing to a `String` never fails.
        let _ = match self {
            Self::Null => out.write_str("null"),
            Self::Text(text) => write!(out, "{}", serde_json::Value::from(text.as_str())),
            Self::Integer(value) => write!(out, "{value}"),
            Self::Decimal(hundredths) => {
                let sign = if *hundredths < 0 { "-" } else { "" };
                let size = hundredths.unsigned_abs();
                write!(out, "\"{sign}{}.{:02}\"", size / 100, size % 100)
            }
            // `Display` writes the shortest digits that read back, never an exponent.
            Self::Float(value) => write!(out, "{value}"),
            Self::Date(days) => write!(out, "\"{}\"", dates::written(*days)),
        };
    }

    /// Writes the canonical bytes of the value at the end of `out` (Accipiter RCP-3.3).
    pub(crate) fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::Null => out.push(0x00),
            Self::Text(text) => {
                out.push(0x05);
                out.extend(u32::try_from(text.len()).unwrap_or(u32::MAX).to_be_bytes());
                out.extend(text.as_bytes());
            }
            Self::Integer(value) => {
                out.push(0x02);
                out.extend(i128::from(*value).to_be_bytes());
            }
            Self::Decimal(hundredths) => {
                out.extend([0x03, DECIMAL_SCALE]);
                out.extend(i128::from(*hundredths).to_be_bytes());
            }
            Self::Float(value) => {
                out.push(0x04);
                // Adding zero turns the negative zero into the positive one.
                out.extend((value + 0.0).to_be_bytes());
            }
            Self::Date(days) => {
                out.push(0x06);
                out.extend(days.to_be_bytes());
            }
        }
    }
}
