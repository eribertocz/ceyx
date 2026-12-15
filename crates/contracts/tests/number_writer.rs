//! Property tests of the writer of the numbers of Accipiter (CON-1.27, RFC 8785 section
//! 3.2.2.3): ENG-5.6.
//!
//! The oracle follows the steps of ECMAScript `Number.prototype.toString`, which RFC 8785 cites,
//! without the shortest formatting of the standard library: for each count of digits from one
//! up, the correctly rounded digits and their two neighbours, kept when they read back to the
//! value; of those of the smallest count, the closest, the even one on a tie. Correct rounding
//! comes from the formatting of the standard library with a precision, which is exact and breaks
//! a tie toward the even digit.

#![cfg(test)]

mod property;

use ceyx_contracts::document::AccipiterNumber;
use proptest::num::f64::{NEGATIVE, NORMAL, POSITIVE, SUBNORMAL, ZERO};
use proptest::prelude::{Strategy, any, prop_assert, prop_assert_eq, prop_oneof};

/// The most significant digits a binary64 value needs to read back (IEEE 754, 5.12.2).
const MOST_DIGITS: usize = 17;

/// The largest count of integer digits written plainly (ECMAScript, `Number::toString`).
const MOST_PLAIN_INTEGER_DIGITS: i32 = 21;

/// The smallest count of integer digits written plainly, as leading zeros after the point.
const FEWEST_PLAIN_INTEGER_DIGITS: i32 = -5;

/// Any finite binary64 value: any bit pattern, and every class of number weighed on its own.
fn finite() -> impl Strategy<Value = f64> {
    prop_oneof![
        any::<u64>().prop_map(f64::from_bits),
        (POSITIVE | NEGATIVE | NORMAL | SUBNORMAL | ZERO),
        (-1e22..1e22_f64),
        (-1e-5..1e-5_f64),
        any::<i32>().prop_map(f64::from),
        (any::<i32>(), -30..30_i32)
            .prop_map(|(digits, exponent)| f64::from(digits) * 10_f64.powi(exponent)),
    ]
    .prop_filter("JSON holds no NaN and no infinity", |value| {
        value.is_finite()
    })
}

/// The text the writer gives for `value`.
fn written(value: f64) -> String {
    let mut text = String::new();
    AccipiterNumber::new(value).unwrap().write(&mut text);
    text
}

/// The digits of a candidate, as an integer, and the power of ten of its last digit.
type Candidate = (u64, i32);

/// The candidate of `digits` and `last_exponent` and its two neighbours of the same count.
fn candidates((digits, last_exponent): Candidate) -> [Candidate; 3] {
    [
        (digits, last_exponent),
        (digits.saturating_sub(1), last_exponent),
        (digits.saturating_add(1), last_exponent),
    ]
}

/// Whether `candidate` reads back to the magnitude `magnitude`.
fn reads_back((digits, last_exponent): Candidate, magnitude: f64) -> bool {
    format!("{digits}e{last_exponent}")
        .parse::<f64>()
        .unwrap()
        .to_bits()
        == magnitude.to_bits()
}

/// The correctly rounded candidate of `count` digits of `magnitude`.
fn rounded(magnitude: f64, count: usize) -> Candidate {
    let scientific = format!("{magnitude:.*e}", count - 1);
    let (mantissa, exponent) = scientific.split_once('e').unwrap();
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i32 = exponent.parse().unwrap();
    (
        digits.parse().unwrap(),
        exponent - i32::try_from(count).unwrap() + 1,
    )
}

/// The shortest digits of the magnitude `magnitude`, without trailing zeros, and the power of
/// ten of the first one.
fn shortest(magnitude: f64) -> (String, i32) {
    for count in 1..=MOST_DIGITS {
        let nearest = rounded(magnitude, count);
        let Some((digits, last_exponent)) = candidates(nearest)
            .into_iter()
            .find(|candidate| reads_back(*candidate, magnitude))
        else {
            continue;
        };
        let text = digits.to_string();
        let first_exponent = last_exponent + i32::try_from(text.len()).unwrap() - 1;
        return (text.trim_end_matches('0').to_owned(), first_exponent);
    }
    panic!("{magnitude:e} needs more than {MOST_DIGITS} digits");
}

/// The text of RFC 8785 for `value`: the steps of ECMAScript `Number::toString`.
fn expected(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let (digits, first_exponent) = shortest(value.abs());
    let count = i32::try_from(digits.len()).unwrap();
    let integer_digits = first_exponent + 1;
    let body = if (count..=MOST_PLAIN_INTEGER_DIGITS).contains(&integer_digits) {
        format!(
            "{digits}{}",
            "0".repeat(usize::try_from(integer_digits - count).unwrap())
        )
    } else if (1..=MOST_PLAIN_INTEGER_DIGITS).contains(&integer_digits) {
        let (integer, fraction) = digits.split_at(usize::try_from(integer_digits).unwrap());
        format!("{integer}.{fraction}")
    } else if (FEWEST_PLAIN_INTEGER_DIGITS..=0).contains(&integer_digits) {
        format!(
            "0.{}{digits}",
            "0".repeat(usize::try_from(-integer_digits).unwrap())
        )
    } else {
        let (first, rest) = digits.split_at(1);
        let point = if rest.is_empty() { "" } else { "." };
        let exponent_sign = if first_exponent < 0 { '-' } else { '+' };
        format!(
            "{first}{point}{rest}e{exponent_sign}{}",
            first_exponent.abs()
        )
    };
    format!("{sign}{body}")
}

#[test]
fn eng_5_6_number_writer_reads_back_to_the_same_value() {
    property::check(&finite(), |value| {
        let text = written(value);
        let read: f64 = text.parse().unwrap();
        let same = if value == 0.0 {
            read.to_bits() == 0
        } else {
            read.to_bits() == value.to_bits()
        };
        prop_assert!(same, "{value:e} written {text}");
        Ok(())
    });
}

#[test]
fn eng_5_6_number_writer_gives_the_form_of_rfc_8785() {
    property::check(&finite(), |value| {
        prop_assert_eq!(written(value), expected(value));
        Ok(())
    });
}

#[test]
fn eng_5_6_number_writer_is_deterministic() {
    property::check(&finite(), |value| {
        prop_assert_eq!(written(value), written(f64::from_bits(value.to_bits())));
        Ok(())
    });
}

#[test]
fn eng_5_6_number_writer_matches_the_samples_of_rfc_8785() {
    let samples: [(u64, &str); 25] = [
        (0x0000_0000_0000_0000, "0"),
        (0x8000_0000_0000_0000, "0"),
        (0x0000_0000_0000_0001, "5e-324"),
        (0x8000_0000_0000_0001, "-5e-324"),
        (0x7fef_ffff_ffff_ffff, "1.7976931348623157e+308"),
        (0xffef_ffff_ffff_ffff, "-1.7976931348623157e+308"),
        (0x4340_0000_0000_0000, "9007199254740992"),
        (0xc340_0000_0000_0000, "-9007199254740992"),
        (0x4430_0000_0000_0000, "295147905179352830000"),
        (0x44b5_2d02_c7e1_4af5, "9.999999999999997e+22"),
        (0x44b5_2d02_c7e1_4af6, "1e+23"),
        (0x44b5_2d02_c7e1_4af7, "1.0000000000000001e+23"),
        (0x444b_1ae4_d6e2_ef4e, "999999999999999700000"),
        (0x444b_1ae4_d6e2_ef4f, "999999999999999900000"),
        (0x444b_1ae4_d6e2_ef50, "1e+21"),
        (0x3eb0_c6f7_a0b5_ed8c, "9.999999999999997e-7"),
        (0x3eb0_c6f7_a0b5_ed8d, "0.000001"),
        (0x41b3_de43_5555_5553, "333333333.3333332"),
        (0x41b3_de43_5555_5554, "333333333.33333325"),
        (0x41b3_de43_5555_5555, "333333333.3333333"),
        (0x41b3_de43_5555_5556, "333333333.3333334"),
        (0x41b3_de43_5555_5557, "333333333.33333343"),
        (0xbecb_f647_612f_3696, "-0.0000033333333333333333"),
        (0x4314_3ff3_c1cb_0959, "1424953923781206.2"),
        (0x4315_53fd_6940_f879, "1500830592155166.2"),
    ];
    for (bits, text) in samples {
        assert_eq!(written(f64::from_bits(bits)), text, "{bits:016x}");
    }
}
