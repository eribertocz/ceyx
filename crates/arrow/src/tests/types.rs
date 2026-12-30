//! Each type of Menura EXE-3.1: its column, and its values in the form of Accipiter.

use std::sync::Arc;

use arrow::array::{
    ArrayRef, BinaryArray, BooleanArray, Date32Array, Decimal128Array, Decimal256Array,
    FixedSizeBinaryArray, Float32Array, Float64Array, Int8Array, Int16Array, Int32Array,
    Int64Array, IntervalMonthDayNanoArray, LargeStringArray, ListArray, Time64MicrosecondArray,
    TimestampMicrosecondArray, TimestampMillisecondArray, TimestampNanosecondArray,
    TimestampSecondArray, UInt8Array, UInt16Array, UInt32Array, UInt64Array,
};
use arrow::datatypes::{DataType, Field, Int32Type, IntervalMonthDayNano, i256};
use ceyx_contracts::document::{AccipiterNumber, AccipiterValue, SafeInteger};
use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementPrecisionText,
    PanelResultElementType,
};

use super::{read_in_pieces, stream_of};
use crate::StreamRefusal;

/// The form and the first value of a column that holds `array` and allows a null.
fn read(array: ArrayRef) -> Result<(PanelResultElement, AccipiterValue), StreamRefusal> {
    let field = Field::new("value", array.data_type().clone(), true);
    let stream = stream_of(vec![field], vec![vec![array]]);
    let (mut columns, mut rows) = read_in_pieces(&stream, 512)?;
    let column = columns.remove(0);
    assert_eq!((column.name.as_str(), column.nullable), ("value", true));
    Ok((column.form, rows.remove(0).remove(0)))
}

fn plain(kind: PanelResultElementType) -> PanelResultElement {
    PanelResultElement {
        bits: None,
        element: None,
        precision: None,
        scale: None,
        signed: None,
        r#type: kind,
        with_time_zone: None,
    }
}

fn number(value: f64) -> AccipiterValue {
    AccipiterValue::Number(AccipiterNumber::new(value).unwrap())
}

fn text(value: &str) -> AccipiterValue {
    AccipiterValue::Text(value.to_owned())
}

/// Requires that the integers `cases` are read with their bits, their sign and their value.
fn assert_integers(cases: Vec<(ArrayRef, i64, bool, AccipiterValue)>) {
    for (array, bits, signed, expected) in cases {
        let form = PanelResultElement {
            bits: SafeInteger::new(bits),
            signed: Some(signed),
            ..plain(PanelResultElementType::Integer)
        };
        assert_eq!(read(array).unwrap(), (form, expected));
    }
}

#[test]
fn con_10_15_con_1_27_an_integer_of_each_width_with_a_sign() {
    let above = 9_007_199_254_740_992;
    assert_integers(vec![
        (
            Arc::new(Int8Array::from(vec![-128])),
            8,
            true,
            number(-128.0),
        ),
        (
            Arc::new(Int16Array::from(vec![-300])),
            16,
            true,
            number(-300.0),
        ),
        (
            Arc::new(Int32Array::from(vec![70_000])),
            32,
            true,
            number(70_000.0),
        ),
        (
            Arc::new(Int64Array::from(vec![above])),
            64,
            true,
            text("9007199254740992"),
        ),
    ]);
}

#[test]
fn con_10_15_con_1_27_an_integer_of_each_width_without_a_sign() {
    assert_integers(vec![
        (
            Arc::new(UInt8Array::from(vec![255])),
            8,
            false,
            number(255.0),
        ),
        (
            Arc::new(UInt16Array::from(vec![65_535])),
            16,
            false,
            number(65_535.0),
        ),
        (Arc::new(UInt32Array::from(vec![1])), 32, false, number(1.0)),
        (
            Arc::new(UInt64Array::from(vec![u64::MAX])),
            64,
            false,
            text("18446744073709551615"),
        ),
    ]);
}

#[test]
fn con_10_15_con_1_27_an_integer_of_128_bits() {
    let wide = |value: i256| -> ArrayRef {
        let values = Decimal256Array::from(vec![value]);
        Arc::new(values.with_precision_and_scale(39, 0).unwrap())
    };
    let largest = "340282366920938463463374607431768211455";
    let unsigned = i256::from_string(largest).unwrap();
    assert_integers(vec![
        (wide(i256::from_i128(-7)), 128, true, number(-7.0)),
        (wide(unsigned), 128, true, text(largest)),
    ]);
}

#[test]
fn con_10_15_con_1_27_a_decimal_and_the_floats() {
    let values = Decimal128Array::from(vec![-125_000_050_i128]);
    let decimal = values.with_precision_and_scale(18, 2).unwrap();
    let form = PanelResultElement {
        precision: SafeInteger::new(18).map(PanelResultElementPrecision::Integer),
        scale: SafeInteger::new(2),
        ..plain(PanelResultElementType::Decimal)
    };
    assert_eq!(
        read(Arc::new(decimal)).unwrap(),
        (form, text("-1250000.50"))
    );

    let float = |bits| PanelResultElement {
        bits: SafeInteger::new(bits),
        ..plain(PanelResultElementType::Float)
    };
    let single: ArrayRef = Arc::new(Float32Array::from(vec![0.1_f32]));
    assert_eq!(
        read(single).unwrap(),
        (float(32), number(f64::from(0.1_f32)))
    );
    for (value, expected) in [
        (0.1, number(0.1)),
        (f64::NAN, text("NaN")),
        (f64::INFINITY, text("Infinity")),
        (f64::NEG_INFINITY, text("-Infinity")),
    ] {
        let array: ArrayRef = Arc::new(Float64Array::from(vec![value]));
        assert_eq!(read(array).unwrap(), (float(64), expected));
    }
}

#[test]
fn con_10_15_con_1_27_a_boolean_bytes_a_uuid_and_an_interval() {
    use PanelResultElementType as Type;
    let uuid = FixedSizeBinaryArray::try_from_iter([[0xAB_u8; 16]].into_iter()).unwrap();
    let interval = IntervalMonthDayNano::new(1, -2, 3_000_000_000);
    let members = vec![
        ("months".to_owned(), number(1.0)),
        ("days".to_owned(), number(-2.0)),
        ("nanoseconds".to_owned(), text("3000000000")),
    ];
    let cases: Vec<(ArrayRef, PanelResultElementType, AccipiterValue)> = vec![
        (
            Arc::new(BooleanArray::from(vec![true])),
            Type::Boolean,
            AccipiterValue::Boolean(true),
        ),
        (
            Arc::new(BinaryArray::from(vec![&[0x00, 0xFF, 0x10][..]])),
            Type::Binary,
            text("AP8Q"),
        ),
        (
            Arc::new(uuid),
            Type::Uuid,
            text("abababab-abab-abab-abab-abababababab"),
        ),
        (
            Arc::new(IntervalMonthDayNanoArray::from(vec![interval])),
            Type::Interval,
            AccipiterValue::Object(members),
        ),
        (
            Arc::new(BooleanArray::from(vec![None::<bool>])),
            Type::Boolean,
            AccipiterValue::Null,
        ),
    ];
    for (array, kind, expected) in cases {
        assert_eq!(read(array).unwrap(), (plain(kind), expected));
    }
}

#[test]
fn con_10_15_con_1_27_a_date_a_time_and_a_timestamp_of_each_precision() {
    use PanelResultElementPrecisionText as Precision;
    let day: ArrayRef = Arc::new(Date32Array::from(vec![11_016]));
    let expected = (plain(PanelResultElementType::Date), text("2000-02-29"));
    assert_eq!(read(day).unwrap(), expected);
    let time: ArrayRef = Arc::new(Time64MicrosecondArray::from(vec![30_600_000_000]));
    let expected = (plain(PanelResultElementType::Time), text("08:30:00.000000"));
    assert_eq!(read(time).unwrap(), expected);

    let second = 1_795_867_203_i64;
    let seconds = TimestampSecondArray::from(vec![second]).with_timezone("UTC");
    let milliseconds = TimestampMillisecondArray::from(vec![second * 1_000 + 120]);
    let microseconds = TimestampMicrosecondArray::from(vec![second * 1_000_000 + 7]);
    let nanoseconds = TimestampNanosecondArray::from(vec![-1]);
    let cases: Vec<(ArrayRef, Precision, bool, &str)> = vec![
        (
            Arc::new(seconds),
            Precision::S,
            true,
            "2026-11-28T12:00:03Z",
        ),
        (
            Arc::new(milliseconds.with_timezone("UTC")),
            Precision::Ms,
            true,
            "2026-11-28T12:00:03.120Z",
        ),
        (
            Arc::new(microseconds),
            Precision::Us,
            false,
            "2026-11-28T12:00:03.000007",
        ),
        (
            Arc::new(nanoseconds),
            Precision::Ns,
            false,
            "1969-12-31T23:59:59.999999999",
        ),
    ];
    for (array, precision, zoned, expected) in cases {
        let form = PanelResultElement {
            precision: Some(PanelResultElementPrecision::Text(precision)),
            with_time_zone: Some(zoned),
            ..plain(PanelResultElementType::Timestamp)
        };
        assert_eq!(read(array).unwrap(), (form, text(expected)));
    }
}

#[test]
fn con_10_15_con_1_27_a_list_with_a_null_inside() {
    let list = ListArray::from_iter_primitive::<Int32Type, _, _>([Some([Some(1), None])]);
    let element = PanelResultElement {
        bits: SafeInteger::new(32),
        signed: Some(true),
        ..plain(PanelResultElementType::Integer)
    };
    let form = PanelResultElement {
        element: Some(Box::new(element)),
        ..plain(PanelResultElementType::List)
    };
    let expected = AccipiterValue::List(vec![number(1.0), AccipiterValue::Null]);
    assert_eq!(read(Arc::new(list)).unwrap(), (form, expected));
}

#[test]
fn con_10_15_a_type_accipiter_does_not_give_is_refused() {
    let texts: ArrayRef = Arc::new(LargeStringArray::from(vec!["a"]));
    assert_eq!(read(texts), Err(StreamRefusal::ColumnType));
    let negative = Decimal128Array::from(vec![5]);
    let negative = negative.with_precision_and_scale(18, -2).unwrap();
    assert_eq!(read(Arc::new(negative)), Err(StreamRefusal::ColumnType));
}

#[test]
fn con_10_15_a_result_without_columns_is_refused() {
    let stream = stream_of(Vec::new(), Vec::new());
    assert_eq!(read_in_pieces(&stream, 64), Err(StreamRefusal::ColumnType));
}

#[test]
fn con_1_27_a_time_outside_a_day_is_no_value() {
    let time: ArrayRef = Arc::new(Time64MicrosecondArray::from(vec![86_400_000_000]));
    assert_eq!(read(time), Err(StreamRefusal::NotArrow));
}

#[test]
fn con_10_15_the_names_the_order_and_the_nulls_of_the_columns_are_kept() {
    let fields = vec![
        Field::new("b", DataType::Int8, false),
        Field::new("a", DataType::Int8, true),
    ];
    let (columns, rows) = read_in_pieces(&stream_of(fields, Vec::new()), 64).unwrap();
    let seen: Vec<_> = columns
        .iter()
        .map(|column| (column.name.as_str(), column.nullable))
        .collect();
    assert_eq!(seen, [("b", false), ("a", true)]);
    assert!(rows.is_empty());
}
