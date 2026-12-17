//! `check_clock` of the S3 store: the IMF-fixdate reader of the `Date` of the store (STO-4.5).
//! The input is the value of `date` of an answer 404, without the bytes a header value cannot
//! hold.
#![no_main]

use ceyx_fuzz::{Answer, static_keys, store, with_neighbor};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let date = input
        .iter()
        .copied()
        .filter(|byte| *byte == b'\t' || (b' '..=b'~').contains(byte) || *byte >= 0x80)
        .collect();
    let answer = Answer {
        status: 404,
        headers: vec![("date", date)],
        body: Vec::new(),
    };
    with_neighbor(&answer, |endpoint, http| async move {
        if let Some(store) = static_keys().and_then(|keys| store(&endpoint, keys, http)) {
            let _ = store.check_clock().await;
        }
    });
});
