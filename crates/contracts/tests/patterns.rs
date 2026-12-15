//! Property tests of the patterns `instant`, `date` and `language` (CON-1.26), whose functions
//! are written without a regular expression engine: ENG-5.6.
//!
//! Each function accepts every text its pattern generates, and decides any text near the form as
//! an oracle of this file does, which reads the numbers of the form instead of its characters.

#![cfg(test)]

mod property;

use ceyx_contracts::document::patterns::{is_date, is_instant, is_language};
use proptest::prelude::{Strategy, any, prop_assert, prop_assert_eq, prop_oneof};
use proptest::string::string_regex;

/// The pattern `date` of CON-1.26.
const DATE: &str = "[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])";

/// The pattern `instant` of CON-1.26.
const INSTANT: &str = "[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]{1,9})?Z";

/// The pattern `language` of CON-1.26.
const LANGUAGE: &str = "[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?";

/// Texts near a date: any digits in its places, some characters changed.
const NEAR_DATE: &str = "[0-9]{3,5}[-/][0-9]{1,3}-[0-9]{1,3}";

/// Texts near an instant: any digits in its places, some characters missing or changed.
const NEAR_INSTANT: &str =
    "[0-9]{4}-[0-9]{2}-[0-9]{2}[Tt ][0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]{0,10}|,[0-9])?[Zz]?";

/// Texts near a language tag: parts of any case and length.
const NEAR_LANGUAGE: &str = "[a-zA-Z]{1,4}([-_][A-Za-z0-9]{1,5}){0,3}";

/// The texts `pattern` generates.
fn matching(pattern: &str) -> impl Strategy<Value = String> {
    string_regex(pattern).unwrap()
}

/// Texts near the form `near`, and any text.
fn near(near: &str) -> impl Strategy<Value = String> {
    prop_oneof![4 => matching(near), 1 => any::<String>()]
}

/// The number of the decimal digits `digits`, or `None` when they are not two or four digits.
fn number(digits: &str) -> Option<u32> {
    let sized = digits.len() == 2 || digits.len() == 4;
    if sized && digits.bytes().all(|byte| byte.is_ascii_digit()) {
        digits.parse().ok()
    } else {
        None
    }
}

/// The oracle of `date`: four digits of a year, a month from 1 to 12 and a day from 1 to 31.
fn date_oracle(text: &str) -> bool {
    let mut parts = text.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    year.len() == 4
        && number(year).is_some()
        && month.len() == 2
        && number(month).is_some_and(|month| (1..=12).contains(&month))
        && day.len() == 2
        && number(day).is_some_and(|day| (1..=31).contains(&day))
}

/// The oracle of `instant`: a date, `T`, a time of day, at most nine digits of fraction, `Z`.
fn instant_oracle(text: &str) -> bool {
    let Some(rest) = text.strip_suffix('Z') else {
        return false;
    };
    let Some((date, time)) = rest.split_once('T') else {
        return false;
    };
    let (clock, fraction) = time
        .split_once('.')
        .map_or((time, None), |(clock, fraction)| (clock, Some(fraction)));
    let fields: Vec<Option<u32>> = clock.split(':').map(number).collect();
    let clock_valid = matches!(
        fields.as_slice(),
        [Some(hour), Some(minute), Some(second)] if *hour <= 23 && *minute <= 59 && *second <= 59
    );
    let fraction_valid = fraction.is_none_or(|digits| {
        (1..=9).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit())
    });
    date_oracle(date) && clock_valid && fraction_valid
}

/// The oracle of `language`: a language of two or three lowercase letters, then optionally a
/// script of four letters, the first uppercase, then optionally a region of two uppercase
/// letters or three digits, and nothing else.
fn language_oracle(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let Some((language, rest)) = parts.split_first() else {
        return false;
    };
    let script = |part: &str| {
        let mut characters = part.chars();
        part.len() == 4
            && characters
                .next()
                .is_some_and(|first| first.is_ascii_uppercase())
            && characters.all(|other| other.is_ascii_lowercase())
    };
    let region = |part: &str| {
        (part.len() == 2 && part.chars().all(|character| character.is_ascii_uppercase()))
            || (part.len() == 3 && part.chars().all(|character| character.is_ascii_digit()))
    };
    let language_valid = (2..=3).contains(&language.len())
        && language
            .chars()
            .all(|character| character.is_ascii_lowercase());
    let rest_valid = match rest {
        [] => true,
        [only] => script(only) || region(only),
        [first, second] => script(first) && region(second),
        _ => false,
    };
    language_valid && rest_valid
}

#[test]
fn eng_5_6_patterns_date_accepts_every_text_of_its_pattern() {
    property::check(&matching(DATE), |text| {
        prop_assert!(is_date(&text), "{text}");
        Ok(())
    });
}

#[test]
fn eng_5_6_patterns_date_decides_as_its_oracle() {
    property::check(&near(NEAR_DATE), |text| {
        prop_assert_eq!(is_date(&text), date_oracle(&text), "{}", text);
        Ok(())
    });
}

#[test]
fn eng_5_6_patterns_instant_accepts_every_text_of_its_pattern() {
    property::check(&matching(INSTANT), |text| {
        prop_assert!(is_instant(&text), "{text}");
        Ok(())
    });
}

#[test]
fn eng_5_6_patterns_instant_decides_as_its_oracle() {
    property::check(&near(NEAR_INSTANT), |text| {
        prop_assert_eq!(is_instant(&text), instant_oracle(&text), "{}", text);
        Ok(())
    });
}

#[test]
fn eng_5_6_patterns_language_accepts_every_text_of_its_pattern() {
    property::check(&matching(LANGUAGE), |text| {
        prop_assert!(is_language(&text), "{text}");
        Ok(())
    });
}

#[test]
fn eng_5_6_patterns_language_decides_as_its_oracle() {
    property::check(&near(NEAR_LANGUAGE), |text| {
        prop_assert_eq!(is_language(&text), language_oracle(&text), "{}", text);
        Ok(())
    });
}

#[test]
fn eng_5_6_patterns_fixed_cases() {
    assert!(is_date("0000-12-31"));
    assert!(!is_date("2026-00-10"));
    assert!(!is_date("2026-13-10"));
    assert!(!is_date("2026-12-32"));
    assert!(is_instant("2026-12-10T23:59:59.123456789Z"));
    assert!(!is_instant("2026-12-10T24:00:00Z"));
    assert!(!is_instant("2026-12-10T09:00:00.Z"));
    assert!(!is_instant("2026-12-10T09:00:00.1234567890Z"));
    assert!(is_language("zh-Hant-TW") && is_language("es-419"));
    assert!(!is_language("en-") && !is_language("en-Latn-Latn") && !is_language("EN"));
}
