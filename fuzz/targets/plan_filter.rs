//! The text of a filter in a query of the planner (CON-3.7): whatever a value is, Menura reads it back
//! as that same value, and nothing else of the query changes.
#![no_main]

use std::sync::LazyLock;

use ceyx_fuzz::filters::{OPERATORS, Reading, Written, literal_of};
use libfuzzer_sys::fuzz_target;

/// The most characters of a value of a filter (CON-3.6).
const MOST_CHARACTERS: usize = 2_000;

/// What each operator writes for a value that means nothing.
static PLAIN: LazyLock<Vec<Reading>> = LazyLock::new(|| {
    let read = |operator| Written::new(operator, "plain").and_then(|written| literal_of(&written));
    (0..OPERATORS.len()).filter_map(read).collect()
});

fuzz_target!(|input: &[u8]| {
    let Some((first, value)) = input.split_first() else {
        return;
    };
    let operator = usize::from(*first) % OPERATORS.len();
    let value: String = String::from_utf8_lossy(value).chars().take(MOST_CHARACTERS).collect();
    let written = Written::new(operator, &value);
    let found = written.as_ref().and_then(literal_of);
    let expected = PLAIN.get(operator).map(|plain| Reading {
        value,
        around: plain.around.clone(),
    });
    assert!(found.is_some() && found == expected);
});
