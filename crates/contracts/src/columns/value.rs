//! Whether a value of Accipiter has the form of its column (CON-1.27), as Accipiter's table of
//! the types in JSON gives it.

use super::form::Form;
use super::text;
use crate::document::{AccipiterNumber, AccipiterValue, JsonPointer};

/// The largest absolute value of an integer written as a number: 2^53 − 1.
const LARGEST_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// The three strings of a `float` that are not numbers.
const FLOAT_WORDS: [&str; 3] = ["NaN", "Infinity", "-Infinity"];

/// Checks `value`, at `place`, which is not `null`, against `form`: calls `invalid` with
/// `place` when it does not have the form, or, for a list, with the place of each element
/// that does not.
pub(super) fn check(
    form: &Form<'_>,
    value: &AccipiterValue,
    place: JsonPointer,
    invalid: &mut dyn FnMut(JsonPointer),
) {
    let Form::List(element) = form else {
        if !fits(form, value) {
            invalid(place);
        }
        return;
    };
    let AccipiterValue::List(items) = value else {
        invalid(place);
        return;
    };
    let element_form = Form::of_element(element);
    for (index, item) in items.iter().enumerate() {
        if !matches!(item, AccipiterValue::Null) {
            check(&element_form, item, place.index(index), invalid);
        }
    }
}

/// Whether `value` has the form `form`, which is not a list.
fn fits(form: &Form<'_>, value: &AccipiterValue) -> bool {
    match (form, value) {
        (Form::Boolean, AccipiterValue::Boolean(_))
        | (Form::Float, AccipiterValue::Number(_))
        | (Form::Text, AccipiterValue::Text(_)) => true,
        (Form::Integer, AccipiterValue::Number(number)) => is_safe_whole(*number),
        (Form::Integer, AccipiterValue::Text(digits)) => text::is_large_integer(digits),
        (Form::Decimal { precision, scale }, AccipiterValue::Text(decimal)) => {
            text::is_decimal(decimal, *precision, *scale)
        }
        (Form::Float, AccipiterValue::Text(word)) => FLOAT_WORDS.contains(&word.as_str()),
        (Form::Binary, AccipiterValue::Text(encoded)) => text::is_base64(encoded),
        (Form::Uuid, AccipiterValue::Text(uuid)) => text::is_uuid(uuid),
        (Form::Date, AccipiterValue::Text(date)) => text::is_date(date.as_bytes()),
        (Form::Time, AccipiterValue::Text(time)) => text::is_time(time),
        (
            Form::Timestamp {
                fraction_digits,
                with_time_zone,
            },
            AccipiterValue::Text(instant),
        ) => text::is_timestamp(instant, *fraction_digits, *with_time_zone),
        (Form::Interval, AccipiterValue::Object(fields)) => is_interval(fields),
        _ => false,
    }
}

/// Whether `number` has no fraction and an absolute value of at most 2^53 − 1.
fn is_safe_whole(number: AccipiterNumber) -> bool {
    let value = number.get();
    value.fract() == 0.0 && value.abs() <= LARGEST_SAFE_INTEGER
}

/// Whether `fields`, each name once, are exactly `months` and `days`, safe whole numbers, and
/// `nanoseconds`, a string of decimal digits.
fn is_interval(fields: &[(String, AccipiterValue)]) -> bool {
    let field = |name: &str| {
        fields
            .iter()
            .find_map(|(known, value)| (known == name).then_some(value))
    };
    let is_whole = |name: &str| matches!(field(name), Some(AccipiterValue::Number(number)) if is_safe_whole(*number));
    let nanoseconds = matches!(
        field("nanoseconds"),
        Some(AccipiterValue::Text(digits)) if text::is_digits(digits)
    );
    fields.len() == 3 && is_whole("months") && is_whole("days") && nanoseconds
}
