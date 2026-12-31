//! The calculations, against results worked out by hand (ENG-4.5).

mod arithmetic;
mod held;
mod matching;
mod ranking;

use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::{AccipiterNumber, AccipiterValue, SafeInteger};
use ceyx_contracts::generated::{
    Decimal, PanelResultCalculatedColumn, PanelResultCalculatedValue, PanelResultElement,
    PanelResultElementPrecision, PanelResultElementType,
};
use ceyx_dates::TimeZoneName;
use ceyx_planner::{
    Calculation, CalculationAsked, CalculationBase, ColumnUsed, MovedPeriods, Pairing, PartPosition,
};

use crate::HeldResult;

/// A column of `kind` named `name`.
fn column(name: &str, kind: PanelResultElementType) -> ResultColumn {
    let number = |value| SafeInteger::new(value);
    let is_decimal = kind == PanelResultElementType::Decimal;
    let precision = number(38).map(PanelResultElementPrecision::Integer);
    ResultColumn {
        name: name.to_owned(),
        form: PanelResultElement {
            bits: None,
            element: None,
            precision: precision.filter(|_| is_decimal),
            scale: number(2).filter(|_| is_decimal),
            signed: None,
            r#type: kind,
            with_time_zone: None,
        },
        nullable: true,
    }
}

/// A cell that is a text, or no value for an empty one.
fn cell(text: &str) -> AccipiterValue {
    if text.is_empty() {
        AccipiterValue::Null
    } else {
        AccipiterValue::Text(text.to_owned())
    }
}

/// A cell that is a number.
fn number(value: f64) -> AccipiterValue {
    AccipiterValue::Number(AccipiterNumber::new(value).unwrap())
}

/// Rows of texts.
fn rows(rows: &[&[&str]]) -> Vec<Vec<AccipiterValue>> {
    let row_of = |row: &&[&str]| row.iter().map(|text| cell(text)).collect();
    rows.iter().map(row_of).collect()
}

/// A result of `columns` and `rows`.
fn held<'a>(columns: &'a [ResultColumn], rows: &'a [Vec<AccipiterValue>]) -> HeldResult<'a> {
    HeldResult::new(columns, rows).unwrap()
}

/// The column `name` of a result, under another name in the answer.
fn used(name: &str) -> ColumnUsed {
    ColumnUsed {
        output: name.to_owned(),
        name: format!("{name}_1"),
    }
}

/// `calculation` of the column `value`.
fn asked(value: &str, calculation: Calculation) -> CalculationAsked {
    CalculationAsked {
        name: "calculated".to_owned(),
        label: "Sales".to_owned(),
        part: PartPosition(0),
        value: used(value),
        calculation,
        not_after: None,
    }
}

/// The column `name` of the second part, matched by `pairing`.
fn of_part(name: &str, pairing: Pairing) -> CalculationBase {
    CalculationBase::OfPart {
        part: PartPosition(1),
        column: used(name),
        pairing,
    }
}

/// The periods of the column `name`, one of `level`, `shift` away.
fn periods(
    name: &str,
    level: ceyx_dates::CalendarUnit,
    shift: ceyx_dates::PeriodShift,
) -> MovedPeriods {
    MovedPeriods {
        output: name.to_owned(),
        level,
        shift,
        zone: TimeZoneName::new("Europe/Madrid").unwrap(),
    }
}

/// What each value of `column` says: its decimal, or the reason it has none.
fn said(column: &PanelResultCalculatedColumn) -> Vec<&str> {
    let say = |value: &PanelResultCalculatedValue| match (&value.value, value.not_computed) {
        (Some(_), None) | (None, Some(_)) => {}
        _ => panic!("a value has a decimal or a reason, and not both"),
    };
    column.values.iter().for_each(say);
    column
        .values
        .iter()
        .map(|value| match &value.value {
            Some(decimal) => Decimal::as_str(decimal),
            None => value.not_computed.unwrap().as_str(),
        })
        .collect()
}
