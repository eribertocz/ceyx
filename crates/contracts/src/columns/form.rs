//! The form a value of a column must have, from the column's `type` and parameters (CON-1.27,
//! CON-10.15).

use crate::document::SafeInteger;
use crate::generated::{
    PanelResultColumn, PanelResultColumnPrecision, PanelResultColumnPrecisionText,
    PanelResultColumnType, PanelResultElement, PanelResultElementPrecision,
    PanelResultElementPrecisionText, PanelResultElementType,
};

/// The form of the values of a column or of the elements of a list.
#[derive(Clone, Copy, Debug)]
pub(super) enum Form<'column> {
    /// `true` or `false`.
    Boolean,
    /// A safe integer number, or the string of a larger one.
    Integer,
    /// A decimal string of at most `precision` digits with exactly `scale` after the point.
    Decimal {
        /// The most digits in all.
        precision: usize,
        /// The digits after the point.
        scale: usize,
    },
    /// Any number, or `"NaN"`, `"Infinity"` or `"-Infinity"`.
    Float,
    /// A string.
    Text,
    /// Base64 with padding.
    Binary,
    /// 36 lowercase canonical characters.
    Uuid,
    /// `YYYY-MM-DD`, a real day.
    Date,
    /// `HH:MM:SS.ffffff`.
    Time,
    /// An instant of a real day.
    Timestamp {
        /// The digits of the fraction: 0, 3, 6 or 9.
        fraction_digits: usize,
        /// Whether it ends with `Z`.
        with_time_zone: bool,
    },
    /// An object of exactly `months`, `days` and `nanoseconds`.
    Interval,
    /// A list, each element `null` or of the form of this element.
    List(&'column PanelResultElement),
    /// No value: the parameters of the type are not those it needs.
    Impossible,
}

/// The type of a column or of an element, whichever of the two it comes from.
#[derive(Clone, Copy)]
enum Kind {
    /// `boolean`.
    Boolean,
    /// `integer`.
    Integer,
    /// `decimal`.
    Decimal,
    /// `float`.
    Float,
    /// `text`.
    Text,
    /// `binary`.
    Binary,
    /// `uuid`.
    Uuid,
    /// `date`.
    Date,
    /// `time`.
    Time,
    /// `timestamp`.
    Timestamp,
    /// `interval`.
    Interval,
    /// `list`.
    List,
}

/// The `precision` of a column or an element: a number of digits or a unit of time.
#[derive(Clone, Copy)]
enum Precision {
    /// The digits of a `decimal`.
    Digits(SafeInteger),
    /// The digits of the fraction of a `timestamp`.
    FractionDigits(usize),
}

/// The parameters of a type that decide the form of its values.
struct Parameters<'column> {
    /// The type.
    kind: Kind,
    /// `precision`.
    precision: Option<Precision>,
    /// `scale`.
    scale: Option<SafeInteger>,
    /// `with_time_zone`.
    with_time_zone: Option<bool>,
    /// `element`.
    element: Option<&'column PanelResultElement>,
}

impl<'column> Form<'column> {
    /// The form of the values of `column`.
    pub(super) fn of_column(column: &'column PanelResultColumn) -> Self {
        Self::of(&Parameters {
            kind: kind_of_column(column.r#type),
            precision: column.precision.as_ref().map(|precision| match precision {
                PanelResultColumnPrecision::Integer(digits) => Precision::Digits(*digits),
                PanelResultColumnPrecision::Text(unit) => {
                    Precision::FractionDigits(column_unit_digits(*unit))
                }
            }),
            scale: column.scale,
            with_time_zone: column.with_time_zone,
            element: column.element.as_ref(),
        })
    }

    /// The form of the elements whose type is `element`.
    pub(super) fn of_element(element: &'column PanelResultElement) -> Self {
        Self::of(&Parameters {
            kind: kind_of_element(element.r#type),
            precision: element.precision.as_ref().map(|precision| match precision {
                PanelResultElementPrecision::Integer(digits) => Precision::Digits(*digits),
                PanelResultElementPrecision::Text(unit) => {
                    Precision::FractionDigits(element_unit_digits(*unit))
                }
            }),
            scale: element.scale,
            with_time_zone: element.with_time_zone,
            element: element.element.as_deref(),
        })
    }

    /// The form of the values of a type of `parameters`.
    fn of(parameters: &Parameters<'column>) -> Self {
        match parameters.kind {
            Kind::Boolean => Self::Boolean,
            Kind::Integer => Self::Integer,
            Kind::Decimal => decimal(parameters.precision, parameters.scale),
            Kind::Float => Self::Float,
            Kind::Text => Self::Text,
            Kind::Binary => Self::Binary,
            Kind::Uuid => Self::Uuid,
            Kind::Date => Self::Date,
            Kind::Time => Self::Time,
            Kind::Timestamp => match (parameters.precision, parameters.with_time_zone) {
                (Some(Precision::FractionDigits(fraction_digits)), Some(with_time_zone)) => {
                    Self::Timestamp {
                        fraction_digits,
                        with_time_zone,
                    }
                }
                _ => Self::Impossible,
            },
            Kind::Interval => Self::Interval,
            Kind::List => parameters.element.map_or(Self::Impossible, Self::List),
        }
    }
}

/// The form `decimal` of `precision` and `scale`, when both are numbers of digits.
fn decimal<'column>(precision: Option<Precision>, scale: Option<SafeInteger>) -> Form<'column> {
    let digits = |value: SafeInteger| usize::try_from(value.get()).ok();
    match (precision, scale) {
        (Some(Precision::Digits(precision)), Some(scale)) => {
            match (digits(precision), digits(scale)) {
                (Some(precision), Some(scale)) => Form::Decimal { precision, scale },
                _ => Form::Impossible,
            }
        }
        _ => Form::Impossible,
    }
}

/// The digits of the fraction of a `timestamp` of the unit `unit`.
const fn column_unit_digits(unit: PanelResultColumnPrecisionText) -> usize {
    match unit {
        PanelResultColumnPrecisionText::S => 0,
        PanelResultColumnPrecisionText::Ms => 3,
        PanelResultColumnPrecisionText::Us => 6,
        PanelResultColumnPrecisionText::Ns => 9,
    }
}

/// The digits of the fraction of a `timestamp` element of the unit `unit`.
const fn element_unit_digits(unit: PanelResultElementPrecisionText) -> usize {
    match unit {
        PanelResultElementPrecisionText::S => 0,
        PanelResultElementPrecisionText::Ms => 3,
        PanelResultElementPrecisionText::Us => 6,
        PanelResultElementPrecisionText::Ns => 9,
    }
}

/// The kind of the column type `kind`.
const fn kind_of_column(kind: PanelResultColumnType) -> Kind {
    match kind {
        PanelResultColumnType::Boolean => Kind::Boolean,
        PanelResultColumnType::Integer => Kind::Integer,
        PanelResultColumnType::Decimal => Kind::Decimal,
        PanelResultColumnType::Float => Kind::Float,
        PanelResultColumnType::Text => Kind::Text,
        PanelResultColumnType::Binary => Kind::Binary,
        PanelResultColumnType::Uuid => Kind::Uuid,
        PanelResultColumnType::Date => Kind::Date,
        PanelResultColumnType::Time => Kind::Time,
        PanelResultColumnType::Timestamp => Kind::Timestamp,
        PanelResultColumnType::Interval => Kind::Interval,
        PanelResultColumnType::List => Kind::List,
    }
}

/// The kind of the element type `kind`.
const fn kind_of_element(kind: PanelResultElementType) -> Kind {
    match kind {
        PanelResultElementType::Boolean => Kind::Boolean,
        PanelResultElementType::Integer => Kind::Integer,
        PanelResultElementType::Decimal => Kind::Decimal,
        PanelResultElementType::Float => Kind::Float,
        PanelResultElementType::Text => Kind::Text,
        PanelResultElementType::Binary => Kind::Binary,
        PanelResultElementType::Uuid => Kind::Uuid,
        PanelResultElementType::Date => Kind::Date,
        PanelResultElementType::Time => Kind::Time,
        PanelResultElementType::Timestamp => Kind::Timestamp,
        PanelResultElementType::Interval => Kind::Interval,
        PanelResultElementType::List => Kind::List,
    }
}
