//! Cursors (CON-31.1, CON-31.2; test cases 13 and 14 of `contracts/http.md`).

use ceyx_clock_and_randomness::WallTime;

use super::{CursorKeys, CursorPlace, read_cursor, write_cursor};

/// The first key of `keys.sessions` of the tests, invented.
const FIRST_KEY: &[u8] = b"0f0e0d0c0b0a09080706050403020100f0e0d0c0b0a090807060504030201000";

/// A second key, invented.
const SECOND_KEY: &[u8] = b"1111111111111111111111111111111111111111111111111111111111111111";

/// The instant the cursors of the tests are made: 2026-06-30T05:00:00Z.
fn made() -> WallTime {
    WallTime::from_unix_nanoseconds(1_782_795_600_000_000_000)
}

/// `hours` after [`made`].
fn after_hours(hours: i128, extra_milliseconds: i128) -> WallTime {
    WallTime::from_unix_nanoseconds(
        made().unix_nanoseconds() + (hours * 3_600_000 + extra_milliseconds) * 1_000_000,
    )
}

/// The place of the tests.
fn place() -> CursorPlace {
    CursorPlace {
        order_key: "2026-06-30T04:59:59.123Z".to_owned(),
        id: "01938f2a-0000-7000-8000-000000000011".to_owned(),
    }
}

/// The keys of `values`.
fn keys(values: &[&[u8]]) -> CursorKeys {
    CursorKeys::from_configured(values).unwrap()
}

#[test]
fn con_31_1_con_31_2_a_cursor_reads_back_its_place_and_has_at_most_512_characters() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), b"act=import", made()).unwrap();
    assert!(text.len() <= 512);
    assert!(!text.contains("01938f2a"));
    assert_eq!(
        read_cursor(&keys, &text, b"act=import", after_hours(24, 0)).unwrap(),
        place()
    );
}

#[test]
fn con_31_1_test_case_13_a_cursor_used_with_other_parameters_is_invalid() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), b"act=import", made()).unwrap();
    let failure = read_cursor(&keys, &text, b"act=move", made()).unwrap_err();
    assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
}

#[test]
fn con_31_2_test_case_13_a_cursor_altered_by_one_character_is_invalid() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), b"", made()).unwrap();
    for index in 0..text.len() {
        let mut altered = text.clone().into_bytes();
        altered[index] = if altered[index] == b'0' { b'1' } else { b'0' };
        let altered = String::from_utf8(altered).unwrap();
        let failure = read_cursor(&keys, &altered, b"", made()).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID", "{index}");
    }
    for text in ["", "zz", &"a".repeat(513)] {
        let failure = read_cursor(&keys, text, b"", made()).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
    }
}

#[test]
fn con_31_2_a_cursor_older_than_24_hours_is_invalid() {
    let keys = keys(&[FIRST_KEY]);
    let text = write_cursor(&keys, &place(), b"", made()).unwrap();
    let failure = read_cursor(&keys, &text, b"", after_hours(24, 1)).unwrap_err();
    assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
}

#[test]
fn con_31_2_test_case_14_a_cursor_of_server_1_is_accepted_by_server_2_with_any_key_of_the_list() {
    let first = keys(&[FIRST_KEY, SECOND_KEY]);
    let text = write_cursor(&first, &place(), b"", made()).unwrap();
    let second = keys(&[FIRST_KEY, SECOND_KEY]);
    assert_eq!(read_cursor(&second, &text, b"", made()).unwrap(), place());
    let rotated = keys(&[SECOND_KEY, FIRST_KEY]);
    assert_eq!(read_cursor(&rotated, &text, b"", made()).unwrap(), place());
    let other = keys(&[SECOND_KEY]);
    let failure = read_cursor(&other, &text, b"", made()).unwrap_err();
    assert_eq!(failure.code_text(), "CYX_HTTP_CURSOR_INVALID");
}

#[test]
fn con_31_2_the_keys_are_64_lowercase_hexadecimal_digits_and_their_debug_shows_none() {
    assert!(CursorKeys::from_configured(&[]).is_err());
    assert!(CursorKeys::from_configured(&[b"ABCD"]).is_err());
    let upper = FIRST_KEY.to_ascii_uppercase();
    assert!(CursorKeys::from_configured(&[&upper]).is_err());
    assert_eq!(
        format!("{:?}", keys(&[FIRST_KEY, SECOND_KEY])),
        "CursorKeys(2)"
    );
}
