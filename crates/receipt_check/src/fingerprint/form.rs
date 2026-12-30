//! The form of the values of a column, read once from its logical type.

use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementPrecisionText,
    PanelResultElementType,
};

/// The bits of the integers whose value the fingerprint writes in 32 bytes, not in 16.
pub(super) const WIDE_BITS: i64 = 128;

/// How the values of a column are read and encoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// A boolean.
    Boolean,
    /// An integer of up to 64 bits.
    Integer,
    /// An integer of 128 bits.
    WideInteger,
    /// A decimal with this many digits after the point.
    Decimal(u8),
    /// A float.
    Float,
    /// A text.
    Text,
    /// Bytes.
    Binary,
    /// A UUID.
    Uuid,
    /// A day.
    Date,
    /// A time of day.
    Time,
    /// A timestamp.
    Timestamp {
        /// The digits of the fraction of a second.
        fraction: u32,
        /// Whether it is an instant, in UTC.
        zoned: bool,
    },
    /// An interval.
    Interval,
    /// A list of values of one form.
    List(Box<Form>),
}

impl Form {
    /// The form of `element`; `None` when a parameter it needs is missing or is none Accipiter
    /// gives.
    pub(super) fn of(element: &PanelResultElement) -> Option<Self> {
        Some(match element.r#type {
            PanelResultElementType::Boolean => Self::Boolean,
            PanelResultElementType::Integer => match element.bits?.get() {
                8 | 16 | 32 | 64 => Self::Integer,
                WIDE_BITS => Self::WideInteger,
                _ => return None,
            },
            PanelResultElementType::Decimal => {
                Self::Decimal(u8::try_from(element.scale?.get()).ok()?)
            }
            PanelResultElementType::Float => Self::Float,
            PanelResultElementType::Text => Self::Text,
            PanelResultElementType::Binary => Self::Binary,
            PanelResultElementType::Uuid => Self::Uuid,
            PanelResultElementType::Date => Self::Date,
            PanelResultElementType::Time => Self::Time,
            PanelResultElementType::Timestamp => Self::Timestamp {
                fraction: fraction_of(element.precision.as_ref()?)?,
                zoned: element.with_time_zone?,
            },
            PanelResultElementType::Interval => Self::Interval,
            PanelResultElementType::List => {
                Self::List(Box::new(Self::of(element.element.as_deref()?)?))
            }
        })
    }
}

/// The digits of the fraction of a second that `precision` has.
const fn fraction_of(precision: &PanelResultElementPrecision) -> Option<u32> {
    match precision {
        PanelResultElementPrecision::Integer(_) => None,
        PanelResultElementPrecision::Text(unit) => Some(match unit {
            PanelResultElementPrecisionText::S => 0,
            PanelResultElementPrecisionText::Ms => 3,
            PanelResultElementPrecisionText::Us => 6,
            PanelResultElementPrecisionText::Ns => 9,
        }),
    }
}
