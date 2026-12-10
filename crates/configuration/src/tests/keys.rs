//! Keys, durations and sizes (CFG-1.2, CFG-1.3).

use super::{duration, key, size};
use crate::{Duration, KeyPath, Size};

#[test]
fn cfg_1_2_a_key_path_has_two_parts_of_lower_case_words() {
    assert_eq!(key("limits.excel_rows").as_str(), "limits.excel_rows");
    assert_eq!(key("session.idle").pointer(), "/session/idle");
    for refused in [
        "session",
        "Session.idle",
        "session.idle.x",
        "session._idle",
        "a__b.c",
        "1a.b",
        "a.b_",
        ".a",
        "a.",
    ] {
        assert!(KeyPath::parse(refused).is_none(), "{refused}");
    }
}

#[test]
fn cfg_1_3_a_duration_is_an_integer_and_a_unit() {
    assert_eq!(duration("0s").as_milliseconds(), 0);
    assert_eq!(duration("250ms").as_milliseconds(), 250);
    assert_eq!(duration("1d").as_milliseconds(), 86_400_000);
    assert_eq!(duration("60s"), duration("1m"));
    assert_eq!(duration("1440m").as_text(), "1440m");
    for refused in [
        "2 h",
        "1h30m",
        "02h",
        "-1h",
        "2",
        "2H",
        "1.5h",
        "h",
        "",
        "+1h",
        "99999999999999999999d",
    ] {
        assert!(Duration::parse(refused).is_none(), "{refused}");
    }
    assert!(Duration::parse("18446744073709551615d").is_none());
}

#[test]
fn cfg_1_3_a_size_is_an_integer_and_a_binary_unit() {
    assert_eq!(size("1KiB").as_bytes(), 1024);
    assert_eq!(size("2MiB").as_bytes(), 2 * 1024 * 1024);
    assert_eq!(size("1GiB").as_bytes(), 1024 * 1024 * 1024);
    assert_eq!(size("1024KiB"), size("1MiB"));
    for refused in ["50MB", "1mib", "1 MiB", "01MiB", "1TiB", "MiB"] {
        assert!(Size::parse(refused).is_none(), "{refused}");
    }
}
