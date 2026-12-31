//! The one writer of the text of a filter (CON-3.7, CON-3.23). No other code of Ceyx writes one.

use ceyx_contracts::document::{JsonPointer, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Date, Decimal};
use ceyx_dates::{Calendar, CalendarUnit, GregorianCalendar, PeriodShift};

use crate::model::{Item, ValueKind};
use crate::names::quoted_reference;

/// The most digits of a number in the expression language of Menura (E0F-9.3).
const MOST_DIGITS: usize = 38;

/// The first year that language writes a date in.
const FIRST_DATE: &str = "0001-01-01";

/// The operators of a filter (CON-3.23).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operator {
    /// `is`.
    Is,
    /// `is_not`.
    IsNot,
    /// `one_of`.
    OneOf,
    /// `none_of`.
    NoneOf,
    /// `between`.
    Between,
    /// `greater_than`.
    GreaterThan,
    /// `at_least`.
    AtLeast,
    /// `less_than`.
    LessThan,
    /// `at_most`.
    AtMost,
    /// `contains`.
    Contains,
    /// `starts_with`.
    StartsWith,
    /// `ends_with`.
    EndsWith,
    /// `is_empty`.
    IsEmpty,
    /// `is_not_empty`.
    IsNotEmpty,
}

impl Operator {
    /// The operator a contract names `name`.
    pub(crate) fn read(name: &str) -> Option<Self> {
        Some(match name {
            "is" => Self::Is,
            "is_not" => Self::IsNot,
            "one_of" => Self::OneOf,
            "none_of" => Self::NoneOf,
            "between" => Self::Between,
            "greater_than" => Self::GreaterThan,
            "at_least" => Self::AtLeast,
            "less_than" => Self::LessThan,
            "at_most" => Self::AtMost,
            "contains" => Self::Contains,
            "starts_with" => Self::StartsWith,
            "ends_with" => Self::EndsWith,
            "is_empty" => Self::IsEmpty,
            "is_not_empty" => Self::IsNotEmpty,
            _ => return None,
        })
    }
}

/// Days in a row, both ends included; an end left open is `None` (CON-8.10).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Days {
    /// The first day.
    pub(crate) from: Option<Date>,
    /// The last day.
    pub(crate) to: Option<Date>,
    /// How long a relative range is; an absolute one is measured (CHT-4.8).
    pub(crate) length: Option<PeriodShift>,
}

/// What a clause keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Test {
    /// The rows whose value passes an operator with these values.
    Values(Operator, Vec<Node>),
    /// The rows of these days.
    Days(Days),
}

/// One condition of a query, all of which hold together (CON-3.6).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Clause<'a> {
    /// Its field.
    pub(crate) field: Item<'a>,
    /// What it keeps.
    pub(crate) test: Test,
    /// The place of the definition it came from.
    pub(crate) origin: JsonPointer,
}

/// The refusal of an operator that does not fit its field or its values (CON-3.6).
pub(crate) const fn unfit() -> Failure {
    Failure::new(ErrorCode::CON_OPERATOR_TYPE)
}

impl Clause<'_> {
    /// The expression of Menura that keeps what this clause does, by the table of CON-3.23.
    ///
    /// # Errors
    ///
    /// `CYX_CON_OPERATOR_TYPE` when the operator does not fit the type of the field, or a value is
    /// not one of that type.
    pub(crate) fn expression(&self, calendar: &GregorianCalendar) -> Result<String, Failure> {
        let field = quoted_reference(self.field.reference());
        match &self.test {
            Test::Days(days) => of_days(&field, self.field.values(), days, calendar),
            Test::Values(operator, values) => {
                of_values(&field, self.field.values(), *operator, values, calendar)
            }
        }
    }
}

/// The expression that keeps the rows of `field` whose value passes `operator` with `values`.
fn of_values(
    field: &str,
    kind: ValueKind,
    operator: Operator,
    values: &[Node],
    calendar: &GregorianCalendar,
) -> Result<String, Failure> {
    let has_days = matches!(kind, ValueKind::Instant | ValueKind::ClockTime);
    if has_days && !matches!(operator, Operator::IsEmpty | Operator::IsNotEmpty) {
        return of_days(field, kind, &days_of(operator, values, calendar)?, calendar);
    }
    let literals: Vec<String> = values
        .iter()
        .map(|value| literal(kind, value, calendar))
        .collect::<Result<_, _>>()?;
    let is_text = kind == ValueKind::Text;
    let is_ordered = matches!(kind, ValueKind::Exact | ValueKind::Float | ValueKind::Date);
    let of_text =
        |function: &str, value: &str| format!("{function}(LOWER({field}), LOWER({value}))");
    Ok(match (operator, literals.as_slice()) {
        (Operator::Is, [value]) => format!("{field} = {value}"),
        (Operator::IsNot, [value]) => format!("({field} <> {value} OR {field} IS NULL)"),
        (Operator::OneOf, [_, ..]) if is_text || is_ordered => {
            format!("{field} IN ({})", literals.join(", "))
        }
        (Operator::NoneOf, [_, ..]) if is_text || is_ordered => {
            format!(
                "(NOT ({field} IN ({})) OR {field} IS NULL)",
                literals.join(", ")
            )
        }
        (Operator::Between, [from, to]) if is_ordered => {
            format!("{field} BETWEEN {from} AND {to}")
        }
        (Operator::GreaterThan, [value]) if is_ordered => format!("{field} > {value}"),
        (Operator::AtLeast, [value]) if is_ordered => format!("{field} >= {value}"),
        (Operator::LessThan, [value]) if is_ordered => format!("{field} < {value}"),
        (Operator::AtMost, [value]) if is_ordered => format!("{field} <= {value}"),
        (Operator::Contains, [value]) if is_text => of_text("CONTAINS", value),
        (Operator::StartsWith, [value]) if is_text => of_text("STARTSWITH", value),
        (Operator::EndsWith, [value]) if is_text => of_text("ENDSWITH", value),
        (Operator::IsEmpty, []) => format!("{field} IS NULL"),
        (Operator::IsNotEmpty, []) => format!("{field} IS NOT NULL"),
        _ => return Err(unfit()),
    })
}

/// The days that `operator` keeps of a field of instants, whose values here are days (CON-3.18).
fn days_of(
    operator: Operator,
    values: &[Node],
    calendar: &GregorianCalendar,
) -> Result<Days, Failure> {
    let day = |value: &Node| match value {
        Node::Text(text) => Date::parse(text).ok_or_else(unfit),
        _ => Err(unfit()),
    };
    let beside = |value: &Node, count| {
        let moved = calendar.moved(&day(value)?, count, CalendarUnit::Day);
        moved.map_err(|_| unfit())
    };
    let (from, to) = match (operator, values) {
        (Operator::Between, [from, to]) => (Some(day(from)?), Some(day(to)?)),
        (Operator::GreaterThan, [value]) => (Some(beside(value, 1)?), None),
        (Operator::AtLeast, [value]) => (Some(day(value)?), None),
        (Operator::LessThan, [value]) => (None, Some(beside(value, -1)?)),
        (Operator::AtMost, [value]) => (None, Some(day(value)?)),
        _ => return Err(unfit()),
    };
    Ok(Days {
        from,
        to,
        length: None,
    })
}

/// The expression that keeps the rows of `field` in `days`: on instants, from the start of the first
/// one to that of the day after the last (CON-3.18).
fn of_days(
    field: &str,
    kind: ValueKind,
    days: &Days,
    calendar: &GregorianCalendar,
) -> Result<String, Failure> {
    let date = |day: &Date| date_literal(day, calendar);
    let next = |day: &Date| {
        calendar
            .moved(day, 1, CalendarUnit::Day)
            .map_err(|_| unfit())
    };
    // The language has no literal of an instant, but the day of one is that of the zone of the query.
    let of_date = |field: &str| {
        Ok(match (&days.from, &days.to) {
            (Some(from), Some(to)) => format!("{field} BETWEEN {} AND {}", date(from)?, date(to)?),
            (Some(from), None) => format!("{field} >= {}", date(from)?),
            (None, Some(to)) => format!("{field} <= {}", date(to)?),
            (None, None) => return Err(unfit()),
        })
    };
    match kind {
        ValueKind::Date => of_date(field),
        ValueKind::Instant => of_date(&format!("CAST({field} AS DATE)")),
        ValueKind::ClockTime => {
            let midnight =
                |day: &Date| Ok(format!("TIMESTAMP '{} 00:00:00'", checked(day, calendar)?));
            let before = |day: &Date| midnight(&next(day)?);
            Ok(match (&days.from, &days.to) {
                (Some(from), Some(to)) => {
                    format!(
                        "({field} >= {} AND {field} < {})",
                        midnight(from)?,
                        before(to)?
                    )
                }
                (Some(from), None) => format!("{field} >= {}", midnight(from)?),
                (None, Some(to)) => format!("{field} < {}", before(to)?),
                (None, None) => return Err(unfit()),
            })
        }
        _ => Err(unfit()),
    }
}

/// `value` as a literal of a field of `kind`.
fn literal(kind: ValueKind, value: &Node, calendar: &GregorianCalendar) -> Result<String, Failure> {
    match (kind, value) {
        (ValueKind::Text, Node::Text(text)) => Ok(format!("'{}'", text.replace('\'', "''"))),
        (ValueKind::Exact | ValueKind::Float, Node::Text(text)) => number_literal(text),
        (ValueKind::Date, Node::Text(text)) => {
            let day = Date::parse(text).ok_or_else(unfit)?;
            date_literal(&day, calendar)
        }
        (ValueKind::Boolean, Node::Boolean(value)) => {
            Ok(if *value { "TRUE" } else { "FALSE" }.to_owned())
        }
        _ => Err(unfit()),
    }
}

/// The number `text` writes, when it is a decimal with no more digits than the language has.
fn number_literal(text: &str) -> Result<String, Failure> {
    let decimal = Decimal::parse(text).ok_or_else(unfit)?;
    let digits = text.bytes().filter(u8::is_ascii_digit).count();
    if digits > MOST_DIGITS {
        return Err(unfit());
    }
    Ok(decimal.as_str().to_owned())
}

/// `day` as a literal.
fn date_literal(day: &Date, calendar: &GregorianCalendar) -> Result<String, Failure> {
    Ok(format!("DATE '{}'", checked(day, calendar)?))
}

/// The text of `day`, when it is a day of the calendar of the language.
fn checked<'a>(day: &'a Date, calendar: &GregorianCalendar) -> Result<&'a str, Failure> {
    let is_real = calendar.moved(day, 0, CalendarUnit::Day).is_ok();
    let text = day.as_str();
    (is_real && text >= FIRST_DATE)
        .then_some(text)
        .ok_or_else(unfit)
}
