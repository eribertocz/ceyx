//! The member `place` and the identifiers of spans (ADM-6.9).

use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use tracing::info_span;

use crate::members::place_of;
use crate::{LogLines, StandardOutput};

#[test]
fn adm_6_9_place_uses_forward_slashes() {
    assert_eq!(
        place_of(Some("crates\\telemetry\\src\\x.rs"), Some(7)).as_deref(),
        Some("crates/telemetry/src/x.rs:7")
    );
}

#[test]
fn adm_6_9_place_longer_than_200_left_out() {
    let file = "a".repeat(199);
    assert_eq!(place_of(Some(&file), Some(7)), None);
}

#[test]
fn adm_6_9_spans_get_distinct_identifiers() {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let subscriber = LogLines::new(clock, Arc::new(StandardOutput));
    let (first, second) = tracing::subscriber::with_default(subscriber, || {
        (info_span!("first").id(), info_span!("second").id())
    });
    let (Some(first), Some(second)) = (first, second) else {
        panic!("a span without an identifier");
    };
    assert_ne!(first, second);
    assert_ne!(first.into_u64(), 0);
    assert_ne!(second.into_u64(), 0);
}
