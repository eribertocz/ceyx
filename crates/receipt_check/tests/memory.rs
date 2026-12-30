//! The memory of the check of a stream does not grow with the result (PRF-3.1). It is the only test
//! of this program, so that no other one uses memory while it measures.

use std::sync::Arc;

use ceyx_accipiter_client::{RequestIdentifier, SessionIdentifier};
use ceyx_arrow::streams_of_tests::{END_BYTES, zones};
use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_receipt_check::{
    CheckReceipts, ExpectedReceipt, FingerprintWorkers, KeysFuture, KeysUnavailable,
    ReceiptByIdentifier, ReceiptChecker, ReceiptFuture, ReceiptKeyring, ReceiptKeys,
    ReceiptRefusal, ResultPart,
};

/// The bytes of a batch: 64 rows with a text of 64 KiB each.
const ROWS: usize = 64;
const TEXT_BYTES: usize = 64 * 1_024;

/// An Accipiter that has neither keys nor receipts.
struct Nothing;

impl ReceiptKeys for Nothing {
    fn fetch(&self) -> KeysFuture<'_> {
        Box::pin(async { Err(KeysUnavailable) })
    }
}

impl ReceiptByIdentifier for Nothing {
    fn receipt<'a>(&'a self, _: &'a RequestIdentifier) -> ReceiptFuture<'a> {
        Box::pin(async { Ok(None) })
    }
}

/// The most memory this program had, in bytes, where the system says it (Linux).
fn peak_bytes() -> Option<usize> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kibibytes: usize = line.trim().strip_suffix(" kB")?.parse().ok()?;
    Some(kibibytes * 1_024)
}

#[tokio::test]
async fn prf_3_1_test_case_8_the_memory_does_not_grow_with_the_result() {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let keyring = ReceiptKeyring::new(Arc::new(Nothing), clock);
    let workers = FingerprintWorkers::half_of_the_cores();
    let checker = ReceiptChecker::new(Arc::new(keyring), workers);
    let text = "x".repeat(TEXT_BYTES);
    let whole = zones(&[&[(text.as_str(), Some(1)); ROWS]]).unwrap();
    let columns = zones(&[]).unwrap().len() - END_BYTES;
    let end = whole.len() - END_BYTES;
    let mut check = checker.check_stream(ExpectedReceipt {
        request_id: RequestIdentifier("request".to_owned()),
        session: SessionIdentifier("session".to_owned()),
        part: ResultPart::Whole,
    });
    check.push(&whole[..columns]).await.unwrap();
    let mut after_a_few = None;
    // The same batch again and again: 256 MiB in all.
    for batch in 0..64 {
        for piece in whole[columns..end].chunks(TEXT_BYTES) {
            check.push(piece).await.unwrap();
        }
        if batch == 7 {
            after_a_few = peak_bytes();
        }
    }
    if let (Some(few), Some(all)) = (after_a_few, peak_bytes()) {
        // The bound of a request (PRF-3.2), of which this uses much less.
        assert!(all - few < 32 * 1_024 * 1_024, "{few} then {all}");
    }
    check.push(&whole[end..]).await.unwrap();
    let verdict = check.finish(&Nothing).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
}
