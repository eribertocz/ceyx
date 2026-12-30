//! The canonical bytes of a value (Accipiter RCP-3.3, the table of the encoding of a row).

use ceyx_contracts::document::AccipiterValue;

use super::form::Form;
use super::reading;

/// The bits every NaN is written with.
const NAN_BITS: u64 = 0x7FF8_0000_0000_0000;

/// Writes the canonical bytes of `value`, of the form `form`, at the end of `out`; `None` when the
/// value is not of that form.
pub(super) fn encode(form: &Form, value: &AccipiterValue, out: &mut Vec<u8>) -> Option<()> {
    match (form, value) {
        (_, AccipiterValue::Null) => out.push(0x00),
        (Form::Boolean, AccipiterValue::Boolean(value)) => out.extend([0x01, u8::from(*value)]),
        (Form::Integer, value) => tagged(0x02, &reading::integer(value)?.to_be_bytes(), out),
        (Form::WideInteger, value) => tagged(0x02, &reading::wide_integer(value)?, out),
        (Form::Decimal(scale), AccipiterValue::Text(text)) => {
            let unscaled = reading::decimal(text, *scale)?;
            out.extend([0x03, *scale]);
            out.extend(unscaled.to_be_bytes());
        }
        (Form::Float, value) => tagged(0x04, &float_bits(reading::float(value)?), out),
        (Form::Text, AccipiterValue::Text(text)) => with_length(0x05, text.as_bytes(), out)?,
        (Form::Date, AccipiterValue::Text(text)) => {
            tagged(0x06, &reading::date(text)?.to_be_bytes(), out);
        }
        (Form::Timestamp { fraction, zoned }, AccipiterValue::Text(text)) => {
            let value = reading::timestamp(text, *fraction, *zoned)?;
            let tag = if *zoned { 0x07 } else { 0x08 };
            tagged(tag, &value.to_be_bytes(), out);
        }
        (Form::Time, AccipiterValue::Text(text)) => {
            tagged(0x09, &reading::time(text)?.to_be_bytes(), out);
        }
        (Form::Binary, AccipiterValue::Text(text)) => {
            with_length(0x0A, &reading::binary(text)?, out)?;
        }
        (Form::Uuid, AccipiterValue::Text(text)) => tagged(0x0B, &reading::uuid(text)?, out),
        (Form::Interval, value) => {
            let (months, days, nanoseconds) = reading::interval(value)?;
            tagged(0x0C, &months.to_be_bytes(), out);
            out.extend(days.to_be_bytes());
            out.extend(nanoseconds.to_be_bytes());
        }
        (Form::List(element), AccipiterValue::List(items)) => {
            tagged(0x0D, &length(items.len())?, out);
            for item in items {
                encode(element, item, out)?;
            }
        }
        _ => return None,
    }
    Some(())
}

/// Writes `tag` and `bytes` at the end of `out`.
fn tagged(tag: u8, bytes: &[u8], out: &mut Vec<u8>) {
    out.push(tag);
    out.extend_from_slice(bytes);
}

/// Writes `tag`, the length of `bytes` and `bytes` at the end of `out`.
fn with_length(tag: u8, bytes: &[u8], out: &mut Vec<u8>) -> Option<()> {
    tagged(tag, &length(bytes.len())?, out);
    out.extend_from_slice(bytes);
    Some(())
}

/// A count or a length, in four bytes in network order.
pub(super) fn length(value: usize) -> Option<[u8; 4]> {
    u32::try_from(value).ok().map(u32::to_be_bytes)
}

/// The eight bytes of `value`: one NaN, and one zero.
fn float_bits(value: f64) -> [u8; 8] {
    if value.is_nan() {
        return NAN_BITS.to_be_bytes();
    }
    // Adding zero turns the negative zero into the positive one.
    (value + 0.0).to_be_bytes()
}
