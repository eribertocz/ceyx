//! The functions of the table of patterns of CON-1.26, each against every part of its pattern.

use crate::document::patterns::{
    is_contract_version_of_major_1, is_date, is_decimal, is_draft_identifier, is_error_code,
    is_identifier, is_identity, is_instant, is_language, is_uuid_version_7, is_version,
};

/// Checks that `matches` accepts every text of `valid` and refuses every text of `invalid`.
fn check(matches: fn(&str) -> bool, valid: &[&str], invalid: &[&str]) {
    for text in valid {
        assert!(matches(text), "refused: {text:?}");
    }
    for text in invalid {
        assert!(!matches(text), "accepted: {text:?}");
    }
}

#[test]
fn con_1_26_the_identifier_pattern() {
    let longest = format!("a{}", "_".repeat(63));
    let too_long = format!("a{}", "b".repeat(64));
    check(
        is_identifier,
        &["ab", "a1", "a_", "p_1", &longest],
        &[
            "", "a", "1a", "_a", "Ab", "aB", "a-b", "a b", "a\n", &too_long,
        ],
    );
}

#[test]
fn con_1_26_draft_identifier_has_the_pattern_of_con_1_23_an_id_or_a_placeholder() {
    check(
        is_draft_identifier,
        &["t_summary", "$1", "$9", "$10", "$9999", "ab"],
        &[
            "$0",
            "$01",
            "$10000",
            "$",
            "$a",
            "T1",
            "1",
            "a",
            "$1 ",
            "t-summary",
            "",
        ],
    );
}

#[test]
fn con_1_26_the_identity_pattern() {
    let hex = "0123456789abcdef".repeat(4);
    let valid = format!("sha256:{hex}");
    let short = format!("sha256:{}", &hex[1..]);
    let long = format!("sha256:{hex}0");
    let upper = format!("sha256:{}", hex.to_uppercase());
    let other = format!("sha512:{hex}");
    let not_hex = format!("sha256:{}g", &hex[1..]);
    check(
        is_identity,
        &[&valid],
        &["", "sha256:", &short, &long, &upper, &other, &not_hex],
    );
}

#[test]
fn con_1_26_the_uuid_version_7_pattern() {
    check(
        is_uuid_version_7,
        &[
            "01938f2a-5b6c-7d8e-9f01-23456789abcd",
            "00000000-0000-7000-8000-000000000000",
            "ffffffff-ffff-7fff-bfff-ffffffffffff",
            "01938f2a-5b6c-7d8e-af01-23456789abcd",
        ],
        &[
            "",
            "01938f2a-5b6c-4d8e-9f01-23456789abcd",
            "01938f2a-5b6c-7d8e-cf01-23456789abcd",
            "01938f2a-5b6c-7d8e-7f01-23456789abcd",
            "01938F2A-5B6C-7D8E-9F01-23456789ABCD",
            "01938f2a5b6c-7d8e-9f01-23456789abcd-",
            "01938f2a-5b6c-7d8e-9f01-23456789abc",
            "01938f2a-5b6c-7d8e-9f01-23456789abcde",
            "01938f2a-5b6c-7d8e-9f01-23456789abcg",
            "01938f2a_5b6c-7d8e-9f01-23456789abcd",
        ],
    );
}

#[test]
fn con_1_26_the_decimal_pattern() {
    check(
        is_decimal,
        &["0", "-0", "7", "-12", "10", "0.5", "-0.50", "123.456"],
        &[
            "", "-", "+1", "01", "-01", "1.", ".5", "1.2.3", "1e3", "1,5", " 1", "0x1",
        ],
    );
}

#[test]
fn con_1_26_the_date_pattern() {
    check(
        is_date,
        &[
            "2026-01-01",
            "0000-12-31",
            "2026-02-31",
            "2026-10-20",
            "2026-09-09",
        ],
        &[
            "",
            "2026-00-01",
            "2026-13-01",
            "2026-01-00",
            "2026-01-32",
            "2026-1-01",
            "2026-01-1",
            "26-01-01",
            "2026/01/01",
            "2026-01-01T",
            "20260-01-01",
            "2026-01-40",
            "2026-0a-01",
            "2026-01-x1",
        ],
    );
}

#[test]
fn con_1_26_the_instant_pattern() {
    check(
        is_instant,
        &[
            "2026-12-10T09:00:00Z",
            "2026-12-10T23:59:59.5Z",
            "2026-12-10T00:00:00.123456789Z",
            "2026-02-31T19:30:00Z",
        ],
        &[
            "",
            "2026-12-10",
            "2026-13-10T09:00:00Z",
            "2026-12-10T24:00:00Z",
            "2026-12-10T09:60:00Z",
            "2026-12-10T09:00:60Z",
            "2026-12-10T09:00:00",
            "2026-12-10T09:00:00z",
            "2026-12-10t09:00:00Z",
            "2026-12-10T09:00:00.Z",
            "2026-12-10T09:00:00.1234567890Z",
            "2026-12-10T09:00:00+00:00",
            "2026-12-10T9:00:00Z",
            "2026-12-10T09:00:00ZZ",
        ],
    );
}

#[test]
fn con_1_26_the_language_pattern() {
    check(
        is_language,
        &[
            "es",
            "spa",
            "en-GB",
            "es-419",
            "zh-Hant",
            "zh-Hant-TW",
            "sr-Latn-001",
        ],
        &[
            "",
            "e",
            "espa",
            "ES",
            "en-gb",
            "en-G",
            "en-GBR",
            "es-41",
            "es-4190",
            "zh-hant",
            "zh-HANT",
            "zh-Han",
            "zh-TW-Hant",
            "en-GB-GB",
            "en_GB",
            "en-",
            "-en",
        ],
    );
}

#[test]
fn con_1_26_the_contract_version_of_major_1_pattern() {
    check(
        is_contract_version_of_major_1,
        &["1.0.0", "1.10.200", "1.00.01"],
        &[
            "",
            "2.0.0",
            "11.0.0",
            "1.0",
            "1.0.0.0",
            "1..0",
            "1.a.0",
            "1.0.0-rc1",
            "01.0.0",
        ],
    );
}

#[test]
fn con_1_26_the_version_pattern() {
    check(
        is_version,
        &["0.0.0", "1.2.3", "10.200.3000", "99999999999.0.0"],
        &[
            "",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "1..3",
            "a.b.c",
            "1.2.3-rc1",
            "-1.2.3",
        ],
    );
}

#[test]
fn con_1_26_the_error_code_pattern() {
    check(
        is_error_code,
        &[
            concat!("CYX", "_A"),
            concat!("CYX", "_1"),
            "CYX_CON_LIMIT",
            concat!("CYX", "__A"),
            concat!("CYX", "_A_1"),
        ],
        &[
            "",
            "CYX_",
            "CYX__",
            concat!("CYX", "_A_"),
            "CYX_a",
            "cyx_A",
            "CYXA",
            "XYZ_A",
            concat!("CYX", "_A-B"),
        ],
    );
}
