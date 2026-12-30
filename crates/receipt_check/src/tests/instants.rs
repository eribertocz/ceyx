//! The instants of a receipt and of a key.

use ceyx_contracts::generated::Instant;

use crate::instant::{contract_instant, wall_time};

#[test]
fn rct_2_1_an_instant_is_the_same_in_utc_and_with_an_offset() {
    let noon = wall_time("2026-11-28T12:00:03.120000Z").unwrap();
    assert_eq!(noon.unix_nanoseconds(), 1_795_867_203_120_000_000);
    assert_eq!(wall_time("2026-11-28T08:00:03.12-04:00"), Some(noon));
    assert_eq!(wall_time("2026-11-28T17:30:03.120000000+05:30"), Some(noon));
    assert!(wall_time("2026-11-28T12:00:03.120001Z").unwrap() > noon);
    for no_instant in [
        "",
        "2026-11-28",
        "2026-11-28T12:00:03",
        "2026-11-28 12:00:03Z",
        "2026-13-28T12:00:03Z",
        "2026-11-28T24:00:03Z",
        "2026-11-28T12:00:03.Z",
        "2026-11-28T12:00:03.1234567890Z",
        "2026-11-28T12:00:03*04:00",
        "26-11-28T12:00:03Z",
        "2026-11-28T12:00:03é04:0",
    ] {
        assert_eq!(wall_time(no_instant), None, "{no_instant}");
    }
}

#[test]
fn con_10_7_the_moment_of_the_data_is_unchanged_when_it_is_in_utc() {
    let written = |text: &str| contract_instant(text).map(|instant| instant.as_str().to_owned());
    let unchanged = "2026-11-28T05:40:00.123456Z";
    assert_eq!(written(unchanged).as_deref(), Some(unchanged));
    assert!(Instant::parse("2026-11-28T01:40:00-04:00").is_none());
    assert_eq!(
        written("2026-11-28T01:40:00-04:00").as_deref(),
        Some("2026-11-28T05:40:00.000Z")
    );
    assert_eq!(written("yesterday"), None);
}
