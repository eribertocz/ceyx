//! Property tests of the writer of the numbers of Accipiter (CON-1.27, RFC 8785 section
//! 3.2.2.3): ENG-5.6.
//!
//! The oracle is the form of RFC 8785, built from the formatting of the standard library: its
//! shortest digits that read back to the same value, written plainly for 10^-6 ≤ |x| < 10^21 and
//! as `<digits>e<sign><exponent>` otherwise.

#![cfg(test)]

mod property;

use ceyx_contracts::document::AccipiterNumber;
use proptest::num::f64::{NEGATIVE, NORMAL, POSITIVE, SUBNORMAL, ZERO};
use proptest::prelude::{Strategy, any, prop_assert, prop_assert_eq, prop_oneof};

/// The smallest magnitude written with plain digits (RFC 8785, 3.2.2.3).
const SMALLEST_PLAIN: f64 = 1e-6;

/// The magnitude from which a number is written with an exponent.
const FIRST_EXPONENTIAL: f64 = 1e21;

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

/// The text of RFC 8785 for `value`, from the formatting of the standard library.
fn expected(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    if (SMALLEST_PLAIN..FIRST_EXPONENTIAL).contains(&value.abs()) {
        return format!("{value}");
    }
    let scientific = format!("{value:e}");
    match scientific.split_once('e') {
        Some((mantissa, exponent)) if !exponent.starts_with('-') => {
            format!("{mantissa}e+{exponent}")
        }
        _ => scientific,
    }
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
    let samples: [(u64, &str); 24] = [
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
    ];
    for (bits, text) in samples {
        assert_eq!(written(f64::from_bits(bits)), text, "{bits:016x}");
    }
}
