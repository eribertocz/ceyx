//! Every value reads back from the text it is written as, at the ends of its type too.

use ceyx_arrow::{ResultColumn, written};
use ceyx_contracts::document::{AccipiterValue, SafeInteger};
use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementPrecisionText,
    PanelResultElementType,
};

use super::world::cell;
use crate::fingerprint::{RowSum, RowsForm};

/// A form without parameters.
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

fn timestamp(unit: PanelResultElementPrecisionText, zoned: bool) -> PanelResultElement {
    PanelResultElement {
        precision: Some(PanelResultElementPrecision::Text(unit)),
        with_time_zone: Some(zoned),
        ..plain(PanelResultElementType::Timestamp)
    }
}

/// The sum of one row with one value; `None` when the value is not of the form.
fn sum(form: PanelResultElement, value: AccipiterValue) -> Option<RowSum> {
    let column = ResultColumn {
        name: "value".to_owned(),
        form,
        nullable: false,
    };
    RowsForm::of(&[column])?.sum([Some([value])])
}

#[test]
fn rct_2_3_a_timestamp_of_each_precision_reads_back_at_the_ends_of_its_type() {
    use PanelResultElementPrecisionText as Unit;
    // Beyond these, a year has more digits than any calendar of a data store.
    let ends = |digits: u32| {
        let most = 253_402_300_799_i64.saturating_mul(10_i64.pow(digits));
        [-most, -1, 0, 1, most]
    };
    for (unit, digits) in [(Unit::S, 0), (Unit::Ms, 3), (Unit::Us, 6), (Unit::Ns, 9)] {
        for zoned in [true, false] {
            for value in ends(digits) {
                let text = written::timestamp(value, digits, zoned);
                assert!(sum(timestamp(unit, zoned), cell(&text)).is_some(), "{text}");
                let other = written::timestamp(value, digits, !zoned);
                assert_eq!(sum(timestamp(unit, zoned), cell(&other)), None, "{other}");
            }
        }
    }
}

#[test]
fn rct_2_3_a_date_reads_back_at_the_ends_of_its_type() {
    for days in [
        i32::MIN,
        -719_529,
        -719_528,
        -1,
        0,
        11_016,
        2_932_896,
        i32::MAX,
    ] {
        let text = written::date(days);
        let date = plain(PanelResultElementType::Date);
        assert!(sum(date, cell(&text)).is_some(), "{text}");
    }
    for no_day in [
        "2026-02-29",
        "2026-13-01",
        "2026-00-01",
        "2026-01-00",
        "2026-1-01",
        "today",
    ] {
        let date = plain(PanelResultElementType::Date);
        assert_eq!(sum(date, cell(no_day)), None, "{no_day}");
    }
}

#[test]
fn rct_2_3_a_decimal_and_an_integer_read_back_at_the_ends_of_their_types() {
    for unscaled in [i128::MIN, -1, 0, 1, i128::MAX] {
        for scale in [0, 2, 38] {
            let decimal = PanelResultElement {
                scale: SafeInteger::new(i64::from(scale)),
                ..plain(PanelResultElementType::Decimal)
            };
            let text = written::decimal(unscaled, scale);
            assert!(sum(decimal, cell(&text)).is_some(), "{text}");
        }
        let wide = PanelResultElement {
            bits: SafeInteger::new(128),
            signed: Some(true),
            ..plain(PanelResultElementType::Integer)
        };
        assert!(
            sum(wide, written::integer(unscaled)).is_some(),
            "{unscaled}"
        );
    }
}

#[test]
fn rct_2_3_a_column_without_the_parameters_of_its_type_has_no_form() {
    use PanelResultElementType as Type;
    let digits = SafeInteger::new(3).map(PanelResultElementPrecision::Integer);
    let a_number_for_a_unit = PanelResultElement {
        precision: digits,
        with_time_zone: Some(true),
        ..plain(Type::Timestamp)
    };
    let odd_bits = PanelResultElement {
        bits: SafeInteger::new(12),
        ..plain(Type::Integer)
    };
    let forms = [Type::Integer, Type::Decimal, Type::Timestamp, Type::List].map(plain);
    for form in forms.into_iter().chain([a_number_for_a_unit, odd_bits]) {
        assert_eq!(sum(form, AccipiterValue::Null), None);
    }
}

#[test]
fn rct_2_3_a_value_of_another_kind_than_its_column_is_refused() {
    use PanelResultElementType as Type;
    let number = written::integer(1);
    for kind in [
        Type::Boolean,
        Type::Text,
        Type::Binary,
        Type::Uuid,
        Type::Time,
        Type::Date,
    ] {
        assert_eq!(sum(plain(kind), number.clone()), None, "{kind:?}");
    }
    for kind in [Type::Float, Type::Interval] {
        assert_eq!(sum(plain(kind), AccipiterValue::Boolean(true)), None);
        assert_eq!(sum(plain(kind), cell("1")), None);
    }
}
