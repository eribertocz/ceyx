//! The member `timestamp` (REL-4.6, ADM-6.9).

use tracing::info;

use super::lines_at;

/// The one line of `info!(event = "x")` at `nanoseconds`.
fn line_at(nanoseconds: i128) -> String {
    let lines = lines_at(nanoseconds, || info!(event = "x"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    lines[0].clone()
}

#[test]
fn rel_4_6_a_clock_outside_its_years_is_written_as_their_nearest_end() {
    for (nanoseconds, time) in [
        (-1, "1970-01-01T00:00:00.000Z"),
        (i128::MIN, "1970-01-01T00:00:00.000Z"),
        (253_402_300_800_000_000_000, "9999-12-31T23:59:59.999Z"),
        (i128::MAX, "9999-12-31T23:59:59.999Z"),
    ] {
        let line = line_at(nanoseconds);
        assert!(
            line.starts_with(&format!("{{\"timestamp\":\"{time}\",\"level\":\"info\",")),
            "{line}"
        );
    }
}

#[test]
fn rel_4_6_adm_6_9_time_written_in_utc_with_milliseconds() {
    for (nanoseconds, time) in [
        (253_402_300_799_999_000_000, "9999-12-31T23:59:59.999Z"),
        (1_709_210_096_789_000_000, "2024-02-29T12:34:56.789Z"),
        (0, "1970-01-01T00:00:00.000Z"),
    ] {
        let line = line_at(nanoseconds);
        assert!(
            line.starts_with(&format!("{{\"timestamp\":\"{time}\",")),
            "{line}"
        );
    }
}
