//! `read_import` of Archive: the reader of an imported dashboard file, stored or deflated, under
//! the limits of an import (EXP-7.4).
#![no_main]

use ceyx_archive::{ImportLimits, read_import};
use libfuzzer_sys::fuzz_target;

/// The limits of an import (EXP-7.4).
const LIMITS: ImportLimits = ImportLimits {
    expanded: 24_000_000,
    members: 2_000,
};

fuzz_target!(|input: &[u8]| {
    let _ = read_import(input, LIMITS);
});
