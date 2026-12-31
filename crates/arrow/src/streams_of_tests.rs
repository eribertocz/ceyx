//! Arrow streams of the results Accipiter publishes as vectors of its fingerprint
//! (`conformance/golden/fingerprint/` of 0.9.0), for the tests of what reads a stream: only this
//! crate writes Arrow. No program of Ceyx has it.

use std::sync::Arc;

use arrow::array::{
    ArrayRef, BinaryArray, BooleanArray, Date32Array, Decimal128Array, Decimal256Array,
    FixedSizeBinaryArray, Float32Array, Float64Array, Int8Array, Int64Array,
    IntervalMonthDayNanoArray, ListArray, RecordBatch, StringArray, Time64MicrosecondArray,
    TimestampMicrosecondArray, TimestampNanosecondArray, UInt64Array,
};
use arrow::buffer::{NullBuffer, OffsetBuffer};
use arrow::datatypes::{DataType, Field, IntervalMonthDayNano, Schema, i256};
use arrow::error::ArrowError;
use arrow::ipc::writer::StreamWriter;

/// The length of the end marker of a stream, its last bytes.
pub const END_BYTES: usize = 8;

/// The stream of a result with the columns `zone`, a text, and `reading_count`, an integer of 64
/// bits that may be null, as in the vectors `empty`, `one-row`, `repeated-row` and `rows-in-order`.
/// Each item of `batches` is one batch of rows.
///
/// # Errors
///
/// The error of the library.
pub fn zones(batches: &[&[(&str, Option<i64>)]]) -> Result<Vec<u8>, ArrowError> {
    let fields = vec![
        Field::new("zone", DataType::Utf8, false),
        Field::new("reading_count", DataType::Int64, true),
    ];
    let arrays = batches.iter().map(|rows| -> Vec<ArrayRef> {
        let zones: StringArray = rows.iter().map(|(zone, _)| Some(*zone)).collect();
        let counts: Int64Array = rows.iter().map(|(_, count)| *count).collect();
        vec![Arc::new(zones), Arc::new(counts)]
    });
    stream(fields, arrays)
}

/// The stream of the vector `every-type`: a row with one value of each type and a row of nulls.
///
/// # Errors
///
/// The error of the library.
pub fn every_type() -> Result<Vec<u8>, ArrowError> {
    let mut columns = numbers()?;
    columns.extend(others()?);
    let fields = columns
        .iter()
        .map(|(name, array)| Field::new(*name, array.data_type().clone(), true))
        .collect();
    let arrays = columns.into_iter().map(|(_, array)| array).collect();
    stream(fields, std::iter::once(arrays))
}

/// The stream of `batches`, whose columns are `fields`.
fn stream(
    fields: Vec<Field>,
    batches: impl Iterator<Item = Vec<ArrayRef>>,
) -> Result<Vec<u8>, ArrowError> {
    let schema = Arc::new(Schema::new(fields));
    let mut writer = StreamWriter::try_new(Vec::new(), &schema)?;
    for arrays in batches {
        writer.write(&RecordBatch::try_new(Arc::clone(&schema), arrays)?)?;
    }
    writer.finish()?;
    writer.into_inner()
}

/// A column of the vector `every-type`: its name, its value and a null.
type Named = (&'static str, ArrayRef);

/// The columns of the vector `every-type` that are a boolean or a number.
fn numbers() -> Result<Vec<Named>, ArrowError> {
    let wide = |value: i256| -> Result<ArrayRef, ArrowError> {
        let values = Decimal256Array::from(vec![Some(value), None]);
        Ok(Arc::new(values.with_precision_and_scale(39, 0)?))
    };
    let energy = Decimal128Array::from(vec![Some(-125_000_050), None]);
    let float = |value: f64| -> ArrayRef { Arc::new(Float64Array::from(vec![Some(value), None])) };
    Ok(vec![
        ("flag", Arc::new(BooleanArray::from(vec![Some(true), None]))),
        ("small", Arc::new(Int8Array::from(vec![Some(-128), None]))),
        (
            "large_unsigned",
            Arc::new(UInt64Array::from(vec![Some(u64::MAX), None])),
        ),
        ("huge", wide(i256::from_i128(i128::MIN))?),
        ("huge_unsigned", wide(i256::from_parts(u128::MAX, 0))?),
        (
            "energy_kwh",
            Arc::new(energy.with_precision_and_scale(18, 2)?),
        ),
        ("ratio", float(0.1)),
        (
            "ratio_single",
            Arc::new(Float32Array::from(vec![Some(0.1), None])),
        ),
        ("not_a_number", float(f64::from_bits(0xFFF0_0000_0000_0123))),
        ("negative_zero", float(-0.0)),
    ])
}

/// The other columns of the vector `every-type`.
fn others() -> Result<Vec<Named>, ArrowError> {
    let measured = TimestampMicrosecondArray::from(vec![Some(1_764_288_000_123_456), None]);
    let meter =
        u128::from_be_bytes(*b"\x0f\x8f\xad\x5b\xd9\xcb\x46\x9f\xa1\x65\x70\x86\x77\x28\x95\x0e");
    let meters = [Some(meter.to_be_bytes()), None].into_iter();
    let window = IntervalMonthDayNano::new(1, -2, 3_000_000_000);
    let tags = ListArray::try_new(
        Arc::new(Field::new("item", DataType::Utf8, true)),
        OffsetBuffer::new(vec![0, 3, 3].into()),
        Arc::new(StringArray::from(vec![Some("a"), None, Some("")])),
        Some(NullBuffer::from(vec![true, false])),
    )?;
    Ok(vec![
        (
            "label",
            Arc::new(StringArray::from(vec![Some("Café ∑ 🌍"), None])),
        ),
        ("day", Arc::new(Date32Array::from(vec![Some(-1), None]))),
        ("measured_at", Arc::new(measured.with_timezone("UTC"))),
        (
            "local_at",
            Arc::new(TimestampNanosecondArray::from(vec![Some(-1), None])),
        ),
        (
            "opens_at",
            Arc::new(Time64MicrosecondArray::from(vec![
                Some(30_600_000_000),
                None,
            ])),
        ),
        (
            "payload",
            Arc::new(BinaryArray::from(vec![Some(&[0x00, 0xFF, 0x10][..]), None])),
        ),
        (
            "meter_id",
            Arc::new(FixedSizeBinaryArray::try_from_sparse_iter_with_size(
                meters, 16,
            )?),
        ),
        (
            "window",
            Arc::new(IntervalMonthDayNanoArray::from(vec![Some(window), None])),
        ),
        ("tags", Arc::new(tags)),
    ])
}
