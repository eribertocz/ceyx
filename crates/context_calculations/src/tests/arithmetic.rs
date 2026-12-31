//! Differences and percentages, each result worked out by hand.

use ceyx_contracts::generated::{Decimal, PanelResultElementType as Type};
use ceyx_planner::{Calculation, CalculationBase, Pairing};

use super::{asked, cell, column, held, number, of_part, rows, said, used};
use crate::{Calculate, CalculationRefusal, ExactCalculations};

/// What `calculation` gives of `value` and `base`, two columns of one row.
fn computed(calculation: fn(CalculationBase) -> Calculation, value: &str, base: &str) -> String {
    let columns = [column("now", Type::Decimal), column("base", Type::Decimal)];
    let rows = rows(&[&[value, base]]);
    let asked = asked("now", calculation(CalculationBase::Column(used("base"))));
    let calculated = ExactCalculations::new().column(&asked, &held(&columns, &rows));
    said(&calculated.unwrap())[0].to_owned()
}

#[test]
fn con_10_6_a_difference_is_exact_at_the_larger_scale() {
    let nines = "9".repeat(38);
    let cases = [
        ("1250000.50", "1000000.40", "250000.10"),
        ("20", "-50", "70"),
        ("-50", "20", "-70"),
        ("-1.5", "-1.50", "0.00"),
        ("1.5", "1.75", "-0.25"),
        ("-1.75", "-1.5", "-0.25"),
        ("0.1", "0.3", "-0.2"),
        ("5", "0", "5"),
        ("0", "-0.00", "0.00"),
        (nines.as_str(), "0", nines.as_str()),
        (
            nines.as_str(),
            "1",
            "99999999999999999999999999999999999998",
        ),
        // One more digit than a decimal has.
        (nines.as_str(), "-1", "overflow"),
        (nines.as_str(), "0.1", "overflow"),
        (
            "123456789012345678901234567890123456",
            "123456789012345678901234567890123455.00",
            "1.00",
        ),
    ];
    for (value, base, expected) in cases {
        assert_eq!(
            computed(Calculation::Difference, value, base),
            expected,
            "{value} {base}"
        );
    }
}

#[test]
fn con_10_6_eng_4_5_a_percentage_has_6_digits_more_than_its_inputs_rounded_half_to_even() {
    let cases = [
        // ENG-4.5, case 20: 1 of 3.
        ("1.00", "3.00", "33.33333333"),
        ("2.00", "3.00", "66.66666667"),
        ("-1.00", "3.00", "-33.33333333"),
        ("40", "100", "40.000000"),
        ("0", "7", "0.000000"),
        ("100", "100", "100.000000"),
        // 0.0000005, 0.0000015, 0.0000025 and 0.0000035: exactly half of the last digit, which goes to
        // the even one.
        ("1", "200000000", "0.000000"),
        ("3", "200000000", "0.000002"),
        ("5", "200000000", "0.000002"),
        ("7", "200000000", "0.000004"),
        ("-7", "200000000", "-0.000004"),
    ];
    for (value, whole, expected) in cases {
        assert_eq!(
            computed(Calculation::PercentageOf, value, whole),
            expected,
            "{value} {whole}"
        );
    }
}

#[test]
fn con_10_11_test_case_8_a_percentage_difference_and_a_base_of_zero_absent_or_negative() {
    let cases = [
        ("1250000.50", "1000000.40", "25.00000000"),
        ("4.00", "3.00", "33.33333333"),
        ("2.00", "3.00", "-33.33333333"),
        ("0", "8", "-100.000000"),
        ("8", "0", "no_basis"),
        ("8", "0.00", "no_basis"),
        ("8", "", "no_basis"),
        ("", "8", "no_basis"),
        ("20", "-50", "negative_base"),
    ];
    for (value, base, expected) in cases {
        let found = computed(Calculation::PercentageDifference, value, base);
        assert_eq!(found, expected, "{value} {base}");
    }
    assert_eq!(computed(Calculation::PercentageOf, "1", "0"), "no_basis");
    assert_eq!(
        computed(Calculation::PercentageOf, "1", "-4"),
        "negative_base"
    );
}

#[test]
fn con_10_6_eng_4_5_a_quotient_lowers_its_scale_until_38_digits_and_then_is_overflow() {
    let ones = "1".repeat(31);
    let cases = [
        // 33 digits before the point: 5 of the 6 after it.
        (ones.as_str(), "1", format!("{ones}00.00000")),
        // 38 digits before the point: none after it, and the scale of the inputs is 0.
        (&"1".repeat(36), "1", format!("{}00", "1".repeat(36))),
        (&"1".repeat(37), "1", "overflow".to_owned()),
        // The scale of the inputs is 2, so it is not lowered under it: 36 digits and 2.
        (
            &format!("{}.00", "1".repeat(34)),
            "1",
            format!("{}00.00", "1".repeat(34)),
        ),
        (
            &format!("{}.00", "1".repeat(35)),
            "1",
            "overflow".to_owned(),
        ),
        // It fits before it is rounded, and has a digit more after: 99.99… goes up.
        (
            &"9".repeat(38),
            &format!("1{}", "0".repeat(37)),
            format!("1000.{}", "0".repeat(6)),
        ),
    ];
    for (value, whole, expected) in cases {
        assert_eq!(
            computed(Calculation::PercentageOf, value, whole),
            expected,
            "{value} {whole}"
        );
    }
}

#[test]
fn con_10_6_the_largest_digits_and_scales_are_divided_without_loss() {
    let smallest = format!("0.{}1", "0".repeat(37));
    let largest = "9".repeat(38);
    assert_eq!(
        computed(Calculation::PercentageOf, &largest, &smallest),
        "overflow"
    );
    // 1e-38 of 1 is 1e-36 %: 38 digits after the point, and 6 more do not fit in 38 digits only
    // when they are not zeros before the first.
    let expected = format!("0.{}1{}", "0".repeat(35), "0".repeat(8));
    assert_eq!(
        computed(Calculation::PercentageOf, &smallest, "1"),
        expected
    );
    assert_eq!(
        computed(Calculation::PercentageDifference, &smallest, &smallest),
        format!("0.{}", "0".repeat(44))
    );
    let hundred = format!("100.{}", "0".repeat(35));
    assert_eq!(
        computed(
            Calculation::PercentageOf,
            &format!("0.{}", "9".repeat(35)),
            &format!("0.{}", "9".repeat(35))
        ),
        hundred
    );
}

#[test]
fn kpi_1_5_a_constant_of_the_author_is_the_base_of_every_row() {
    let columns = [
        column("sales", Type::Decimal),
        column("orders", Type::Integer),
    ];
    let target = CalculationBase::Constant(Decimal::parse("1250").unwrap());
    let rows = [
        vec![cell("500.00"), number(1_250.0)],
        vec![cell("1249.50"), number(-3.0)],
        vec![cell(""), cell("9007199254740993")],
    ];
    let result = held(&columns, &rows);
    let of = |name| {
        let asked = asked(name, Calculation::PercentageOf(target.clone()));
        ExactCalculations::new().column(&asked, &result).unwrap()
    };
    let sales = of("sales");
    assert_eq!(said(&sales), ["40.00000000", "99.96000000", "no_basis"]);
    assert_eq!(sales.of, ["sales_1"]);
    // 9007199254740993 / 1250 × 100, which no binary64 holds.
    let expected = ["100.000000", "-0.240000", "720575940379279.440000"];
    assert_eq!(said(&of("orders")), expected);
}

#[test]
fn con_10_6_only_exact_columns_are_calculated_and_nothing_of_them_is_told() {
    let columns = [column("rate", Type::Float), column("sales", Type::Decimal)];
    let rows = [vec![number(0.5), cell("NaN")]];
    let result = held(&columns, &rows);
    let refused = |value: &str, base: CalculationBase| {
        let asked = asked(value, Calculation::Difference(base));
        ExactCalculations::new()
            .column(&asked, &result)
            .unwrap_err()
    };
    let of = |name: &str| CalculationBase::Column(used(name));
    assert_eq!(refused("rate", of("sales")), CalculationRefusal::NotExact);
    assert_eq!(refused("sales", of("sales")), CalculationRefusal::NotExact);
    assert_eq!(
        refused("other", of("sales")),
        CalculationRefusal::ColumnMissing
    );
    let columns = [
        column("sales", Type::Decimal),
        column("base", Type::Decimal),
    ];
    let short = [vec![cell("1")]];
    let asked_of = |base| asked("sales", Calculation::Difference(base));
    let result = held(&columns, &short);
    let calculations = ExactCalculations::new();
    let missing = calculations.column(&asked_of(of("base")), &result);
    assert_eq!(missing, Err(CalculationRefusal::ColumnMissing));
    let paired = asked_of(of_part("sales", Pairing::default()));
    let other = Err(CalculationRefusal::OtherBase);
    assert_eq!(calculations.column(&paired, &result), other);
    let same = asked_of(of("base"));
    assert_eq!(
        calculations.paired_column(&same, &[], &result, &result),
        other
    );
}
