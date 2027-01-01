//! A value of an Arrow array in the form Accipiter gives it in `json` (CON-1.27).

use arrow::array::{Array, ArrowPrimitiveType, AsArray};
use arrow::datatypes::{
    DataType, Date32Type, Decimal128Type, Decimal256Type, Float32Type, Float64Type, Int8Type,
    Int16Type, Int32Type, Int64Type, IntervalMonthDayNanoType, Time64MicrosecondType, TimeUnit,
    TimestampMicrosecondType, TimestampMillisecondType, TimestampNanosecondType,
    TimestampSecondType, UInt8Type, UInt16Type, UInt32Type, UInt64Type,
};
use ceyx_contracts::document::AccipiterValue;

use crate::written;

/// The value of `array` at `place`, which is one of its places; `None` when the type of the array
/// is none of a result, or the value is out of its bounds.
pub(crate) fn value_at(array: &dyn Array, place: usize) -> Option<AccipiterValue> {
    if array.is_null(place) {
        return Some(AccipiterValue::Null);
    }
    match array.data_type() {
        DataType::Boolean => array
            .as_boolean_opt()
            .map(|values| AccipiterValue::Boolean(values.value(place))),
        DataType::Decimal128(_, scale) => {
            let scale = u8::try_from(*scale).ok()?;
            let unscaled = native::<Decimal128Type>(array, place)?;
            Some(AccipiterValue::Text(written::decimal(unscaled, scale)))
        }
        DataType::Float32 => {
            native::<Float32Type>(array, place).map(|value| written::float(f64::from(value)))
        }
        DataType::Float64 => native::<Float64Type>(array, place).map(written::float),
        DataType::Utf8 => array
            .as_string_opt::<i32>()
            .map(|values| AccipiterValue::Text(values.value(place).to_owned())),
        DataType::Binary => array
            .as_binary_opt::<i32>()
            .map(|values| AccipiterValue::Text(written::binary(values.value(place)))),
        DataType::FixedSizeBinary(_) => {
            let bytes = array.as_fixed_size_binary_opt()?.value(place);
            let bytes = <[u8; 16]>::try_from(bytes).ok()?;
            Some(AccipiterValue::Text(written::uuid(bytes)))
        }
        DataType::List(_) => {
            let items = array.as_list_opt::<i32>()?.value(place);
            (0..items.len())
                .map(|item| value_at(items.as_ref(), item))
                .collect::<Option<_>>()
                .map(AccipiterValue::List)
        }
        DataType::Date32 | DataType::Time64(_) | DataType::Timestamp(..) => {
            instant_at(array, place).map(AccipiterValue::Text)
        }
        DataType::Interval(_) => {
            let value = native::<IntervalMonthDayNanoType>(array, place)?;
            Some(written::interval(
                value.months,
                value.days,
                value.nanoseconds,
            ))
        }
        _ => integer_at(array, place),
    }
}

/// The integer of `array` at `place`.
fn integer_at(array: &dyn Array, place: usize) -> Option<AccipiterValue> {
    let value = match array.data_type() {
        DataType::Int8 => i128::from(native::<Int8Type>(array, place)?),
        DataType::Int16 => i128::from(native::<Int16Type>(array, place)?),
        DataType::Int32 => i128::from(native::<Int32Type>(array, place)?),
        DataType::Int64 => i128::from(native::<Int64Type>(array, place)?),
        DataType::UInt8 => i128::from(native::<UInt8Type>(array, place)?),
        DataType::UInt16 => i128::from(native::<UInt16Type>(array, place)?),
        DataType::UInt32 => i128::from(native::<UInt32Type>(array, place)?),
        DataType::UInt64 => i128::from(native::<UInt64Type>(array, place)?),
        DataType::Decimal256(..) => {
            let value = native::<Decimal256Type>(array, place)?;
            return Some(
                value
                    .to_i128()
                    .map_or_else(|| AccipiterValue::Text(value.to_string()), written::integer),
            );
        }
        _ => return None,
    };
    Some(written::integer(value))
}

/// The day, the time or the timestamp of `array` at `place`.
fn instant_at(array: &dyn Array, place: usize) -> Option<String> {
    let DataType::Timestamp(unit, zone) = array.data_type() else {
        return match array.data_type() {
            DataType::Date32 => native::<Date32Type>(array, place).map(written::date),
            _ => native::<Time64MicrosecondType>(array, place).and_then(written::time),
        };
    };
    let (value, fraction) = match unit {
        TimeUnit::Second => (native::<TimestampSecondType>(array, place)?, 0),
        TimeUnit::Millisecond => (native::<TimestampMillisecondType>(array, place)?, 3),
        TimeUnit::Microsecond => (native::<TimestampMicrosecondType>(array, place)?, 6),
        TimeUnit::Nanosecond => (native::<TimestampNanosecondType>(array, place)?, 9),
    };
    Some(written::timestamp(value, fraction, zone.is_some()))
}

/// The value of `array` at `place`, when it is an array of `T`.
fn native<T: ArrowPrimitiveType>(array: &dyn Array, place: usize) -> Option<T::Native> {
    array
        .as_primitive_opt::<T>()
        .map(|values| values.value(place))
}
