//! The logical type of a column, from the Arrow type that the executor contract of Menura gives to
//! each one (Menura EXE-3.1).

use arrow::datatypes::{DataType, Field, IntervalUnit, TimeUnit};
use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementPrecisionText,
    PanelResultElementType,
};

use crate::column::ResultColumn;
use crate::refusal::StreamRefusal;

/// The column that `field` announces.
///
/// # Errors
///
/// [`StreamRefusal::ColumnType`] when its type is none of a result.
pub(crate) fn column_of(field: &Field) -> Result<ResultColumn, StreamRefusal> {
    Ok(ResultColumn {
        name: field.name().clone(),
        form: form_of(field.data_type())?,
        nullable: field.is_nullable(),
    })
}

/// The form of a value of `data_type`.
fn form_of(data_type: &DataType) -> Result<PanelResultElement, StreamRefusal> {
    use PanelResultElementType as Type;
    Ok(match data_type {
        DataType::Boolean => plain(Type::Boolean),
        DataType::Int8 => integer(8, true),
        DataType::Int16 => integer(16, true),
        DataType::Int32 => integer(32, true),
        DataType::Int64 => integer(64, true),
        DataType::UInt8 => integer(8, false),
        DataType::UInt16 => integer(16, false),
        DataType::UInt32 => integer(32, false),
        DataType::UInt64 => integer(64, false),
        DataType::Decimal256(39, 0) => integer(128, true),
        DataType::Decimal128(precision, scale @ 0..) => PanelResultElement {
            precision: number(*precision).map(PanelResultElementPrecision::Integer),
            scale: number(scale.unsigned_abs()),
            ..plain(Type::Decimal)
        },
        DataType::Float32 => float(32),
        DataType::Float64 => float(64),
        DataType::Utf8 => plain(Type::Text),
        DataType::Binary => plain(Type::Binary),
        DataType::FixedSizeBinary(16) => plain(Type::Uuid),
        DataType::Date32 => plain(Type::Date),
        DataType::Time64(TimeUnit::Microsecond) => plain(Type::Time),
        DataType::Timestamp(unit, zone) => PanelResultElement {
            precision: Some(PanelResultElementPrecision::Text(precision_of(*unit))),
            with_time_zone: Some(zone.is_some()),
            ..plain(Type::Timestamp)
        },
        DataType::Interval(IntervalUnit::MonthDayNano) => plain(Type::Interval),
        DataType::List(item) => PanelResultElement {
            element: Some(Box::new(form_of(item.data_type())?)),
            ..plain(Type::List)
        },
        _ => return Err(StreamRefusal::ColumnType),
    })
}

/// The type `kind` without parameters.
const fn plain(kind: PanelResultElementType) -> PanelResultElement {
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

/// An integer of `bits`, with sign when it is `signed`.
fn integer(bits: u8, signed: bool) -> PanelResultElement {
    PanelResultElement {
        bits: number(bits),
        signed: Some(signed),
        ..plain(PanelResultElementType::Integer)
    }
}

/// A float of `bits`.
fn float(bits: u8) -> PanelResultElement {
    PanelResultElement {
        bits: number(bits),
        ..plain(PanelResultElementType::Float)
    }
}

/// A parameter of a type.
fn number(value: u8) -> Option<SafeInteger> {
    SafeInteger::new(i64::from(value))
}

/// The precision of a timestamp in `unit` (Menura EXE-3.3).
const fn precision_of(unit: TimeUnit) -> PanelResultElementPrecisionText {
    match unit {
        TimeUnit::Second => PanelResultElementPrecisionText::S,
        TimeUnit::Millisecond => PanelResultElementPrecisionText::Ms,
        TimeUnit::Microsecond => PanelResultElementPrecisionText::Us,
        TimeUnit::Nanosecond => PanelResultElementPrecisionText::Ns,
    }
}
