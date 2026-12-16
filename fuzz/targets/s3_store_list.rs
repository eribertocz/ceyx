//! `list` of the S3 store: the XML reader of the answer of `ListObjectsV2` (9.3.2, STO-4.18).
//! The input is the body of an answer 200, given to every page asked.
#![no_main]

use ceyx_fuzz::{Answer, static_keys, store, with_neighbor};
use ceyx_storage::store::ObjectStore;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let answer = Answer {
        status: 200,
        headers: vec![("content-type", b"application/xml".to_vec())],
        body: input.to_vec(),
    };
    with_neighbor(&answer, |endpoint, http| async move {
        if let Some(store) = static_keys().and_then(|keys| store(&endpoint, keys, http)) {
            let _ = store.list("").await;
        }
    });
});
