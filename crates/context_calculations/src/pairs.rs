//! The rows of two results, matched.

use std::collections::HashMap;

use ceyx_contracts::document::{AccipiterValue, SafeInteger};
use ceyx_contracts::generated::{Date, Instant, PanelResultPair, PanelResultPairStatus};
use ceyx_dates::{Calendar, GregorianCalendar};
use ceyx_planner::{MovedPeriods, Pairing};

use crate::calculate::CalculationRefusal;
use crate::held::HeldResult;

/// The characters of a date, which every form of a date or an instant starts with.
const DATE_LENGTH: usize = 10;

/// What tells a row from the others: its values of some columns, each with its kind before it and
/// its length, so that no two different ones are written the same.
pub(crate) type Key = String;

/// The key of `row` by its values at `places`.
pub(crate) fn key_of(row: &[AccipiterValue], places: &[usize]) -> Key {
    let mut key = String::new();
    for place in places {
        write_key(&mut key, row.get(*place).unwrap_or(&AccipiterValue::Null));
    }
    key
}

/// Writes `value` at the end of `key`.
fn write_key(key: &mut String, value: &AccipiterValue) {
    let (kind, text) = match value {
        AccipiterValue::Null => ('z', String::new()),
        AccipiterValue::Boolean(value) => ('b', value.to_string()),
        AccipiterValue::Number(number) => {
            let mut text = String::new();
            number.write(&mut text);
            ('n', text)
        }
        AccipiterValue::Text(text) => ('t', text.clone()),
        AccipiterValue::List(items) => {
            let mut text = String::new();
            for item in items {
                write_key(&mut text, item);
            }
            ('l', text)
        }
        AccipiterValue::Object(members) => {
            let mut text = String::new();
            for (name, member) in members {
                write_key(&mut text, &AccipiterValue::Text(name.clone()));
                write_key(&mut text, member);
            }
            ('o', text)
        }
    };
    key.push(kind);
    key.push_str(&text.len().to_string());
    key.push(':');
    key.push_str(&text);
}

/// The rows of `now` and `then` matched as `pairing` says: those of `now` in their order, then those
/// only in `then`. Two periods of `now` may have one of `then`, as the last days of a month do.
pub(crate) fn matched(
    calendar: &GregorianCalendar,
    pairing: &Pairing,
    now: &HeldResult<'_>,
    then: &HeldResult<'_>,
) -> Result<Vec<PanelResultPair>, CalculationRefusal> {
    let keys_of_now = keys(calendar, pairing, now, true)?;
    let keys_of_then = keys(calendar, pairing, then, false)?;
    let rows_of_then: HashMap<&Key, usize> = keys_of_then
        .iter()
        .enumerate()
        .map(|(row, key)| (key, row))
        .collect();
    let mut is_matched = vec![false; keys_of_then.len()];
    let mut pairs = Vec::with_capacity(keys_of_now.len());
    for (row, key) in keys_of_now.iter().enumerate() {
        let of_then = rows_of_then.get(key).copied();
        if let Some(found) = of_then.and_then(|found| is_matched.get_mut(found)) {
            *found = true;
        }
        pairs.push(pair(Some(row), of_then));
    }
    let only_then = is_matched.iter().enumerate().filter(|(_, found)| !**found);
    pairs.extend(only_then.map(|(row, _)| pair(None, Some(row))));
    Ok(pairs)
}

/// The row of `now` of `pair`.
pub(crate) fn row_of_now(pair: &PanelResultPair) -> Option<usize> {
    row(pair.now)
}

/// The row of `then` of `pair`.
pub(crate) fn row_of_then(pair: &PanelResultPair) -> Option<usize> {
    row(pair.then)
}

/// The row `position` names.
fn row(position: Option<SafeInteger>) -> Option<usize> {
    usize::try_from(position?.get()).ok()
}

/// The pair of the row `now` and the row `then`.
fn pair(now: Option<usize>, then: Option<usize>) -> PanelResultPair {
    let position = |row: usize| i64::try_from(row).ok().and_then(SafeInteger::new);
    PanelResultPair {
        now: now.and_then(position),
        status: match (now, then) {
            (Some(_), Some(_)) => PanelResultPairStatus::Both,
            (_, None) => PanelResultPairStatus::New,
            (None, Some(_)) => PanelResultPairStatus::Gone,
        },
        then: then.and_then(position),
    }
}

/// The key of each row of `result`: its members, and its period, which is moved when `is_moved`.
fn keys(
    calendar: &GregorianCalendar,
    pairing: &Pairing,
    result: &HeldResult<'_>,
    is_moved: bool,
) -> Result<Vec<Key>, CalculationRefusal> {
    let places = result.places_of(&pairing.members)?;
    let periods = pairing.periods.as_ref();
    let place_of_period = periods
        .map(|periods| result.place_of(&periods.output))
        .transpose()?;
    let key_of_row = |row: &Vec<AccipiterValue>| {
        let mut key = key_of(row, &places);
        if let Some((periods, place)) = periods.zip(place_of_period) {
            let value = row.get(place).unwrap_or(&AccipiterValue::Null);
            write_key(&mut key, &period(calendar, periods, value, is_moved)?);
        }
        Ok(key)
    };
    result.rows().iter().map(key_of_row).collect()
}

/// The first day of the period `value` starts, or of that period moved. No value has no period, and
/// stays so.
fn period(
    calendar: &GregorianCalendar,
    periods: &MovedPeriods,
    value: &AccipiterValue,
    is_moved: bool,
) -> Result<AccipiterValue, CalculationRefusal> {
    let text = match value {
        AccipiterValue::Null => return Ok(AccipiterValue::Null),
        AccipiterValue::Text(text) => text,
        _ => return Err(CalculationRefusal::NotPeriods),
    };
    let day = match Instant::parse(text) {
        Some(instant) => calendar.day_at(&instant, &periods.zone).ok(),
        // A date, or a time of a clock without a zone.
        None => text.get(..DATE_LENGTH).and_then(Date::parse),
    };
    let day = day.ok_or(CalculationRefusal::NotPeriods)?;
    let range = if is_moved {
        calendar.moved_period(&day, periods.level, periods.shift)
    } else {
        calendar.period_of(&day, periods.level)
    };
    let first = range.map_err(|_| CalculationRefusal::NotPeriods)?.first;
    Ok(AccipiterValue::Text(first.as_str().to_owned()))
}
