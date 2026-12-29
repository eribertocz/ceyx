//! `CheckReceipts::check_stream` (RCT-2.3, RCT-2.7), with the input as an Arrow stream, cut in
//! pieces of as many bytes as its first byte says. Its receipt is the one Accipiter publishes, which
//! is of no session: whatever the input, nothing passes.
#![no_main]

use ceyx_accipiter_client::CompactReceipt;
use ceyx_fuzz::receipts::{Checking, OneReceipt, expected};
use ceyx_receipt_check::CheckReceipts;
use libfuzzer_sys::fuzz_target;

/// The receipt that Accipiter publishes.
const RECEIPT: &str = include_str!("../../crates/receipt_check/src/tests/accipiter/receipt.jws");

fuzz_target!(|input: &[u8]| {
    let (Some(checking), Some((first, stream))) = (Checking::shared(), input.split_first()) else {
        return;
    };
    let receipts = OneReceipt(CompactReceipt(RECEIPT.trim_end().to_owned()));
    checking.runtime.block_on(async {
        let mut check = checking.checker.check_stream(expected());
        for piece in stream.chunks(usize::from(*first) + 1) {
            if check.push(piece).await.is_err() {
                break;
            }
        }
        assert!(check.finish(&receipts).await.is_err());
    });
});
