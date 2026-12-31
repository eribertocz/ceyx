//! A stream as it passes, its end and its receipt (RCT-2.3, RCT-2.7).

use ceyx_accipiter_client::CallFailure;
use ceyx_arrow::MOST_MESSAGE_BYTES;
use ceyx_arrow::streams_of_tests::{END_BYTES, every_type, zones};
use ceyx_contracts::error::{ErrorCode, Failure};

use super::vectors::vector;
use super::world::{Receipts, World, expected, receipt_of};
use crate::{CheckReceipts, ReceiptRefusal};

fn stream() -> Vec<u8> {
    zones(&[&[("North", Some(1_250))]]).unwrap()
}

fn receipts() -> Receipts {
    Receipts::answering(Ok(Some(receipt_of(&vector("one-row"), &[]))))
}

#[tokio::test]
async fn rct_2_7_test_case_15_a_stream_that_ends_well_asks_for_its_receipt_once() {
    let world = World::new();
    for piece in [1, 8, 1_000_000] {
        let receipts = receipts();
        let verdict = world.check_stream(&stream(), piece, &receipts).await;
        assert!(verdict.is_ok());
        assert_eq!(receipts.asked(), [expected().request_id]);
    }
}

#[tokio::test]
async fn rct_2_7_test_case_14_a_stream_whose_receipt_does_not_exist_is_refused() {
    let world = World::new();
    let nothing = Receipts::answering(Ok(None));
    let verdict = world.check_stream(&stream(), 64, &nothing).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    assert_eq!(nothing.asked().len(), 1);
}

#[tokio::test]
async fn rct_2_7_a_call_that_fails_says_nothing_of_the_receipt() {
    let world = World::new();
    let failure = CallFailure::Call(Failure::new(ErrorCode::ADM_CALL_TIMEOUT));
    let failing = Receipts::answering(Err(failure.clone()));
    let verdict = world.check_stream(&stream(), 64, &failing).await;
    assert_eq!(verdict, Err(ReceiptRefusal::NotRead(failure)));
}

#[tokio::test]
async fn rct_2_7_a_stream_without_its_end_marker_is_refused_and_asks_for_no_receipt() {
    let world = World::new();
    let whole = stream();
    for length in [0, 8, whole.len() - END_BYTES, whole.len() - 1] {
        let receipts = receipts();
        let verdict = world.check_stream(&whole[..length], 64, &receipts).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{length}");
        assert!(receipts.asked().is_empty());
    }
}

#[tokio::test]
async fn rct_2_3_a_stream_changed_after_its_first_part_is_refused_at_its_end() {
    let world = World::new();
    let (north, east) = (("North", Some(1_250)), ("East", Some(-7)));
    let changed = zones(&[&[north], &[("South", None)], &[("East", Some(-8))]]).unwrap();
    let whole = zones(&[&[north], &[("South", None)], &[east]]).unwrap();
    let receipt = receipt_of(&vector("rows-in-order"), &[]);
    for (stream, accepted) in [(whole, true), (changed, false)] {
        let receipts = Receipts::answering(Ok(Some(receipt.clone())));
        let mut check = world.checker.check_stream(expected());
        for piece in stream.chunks(100) {
            assert_eq!(check.push(piece).await, Ok(()));
        }
        assert_eq!(check.finish(&receipts).await.is_ok(), accepted);
    }
}

#[tokio::test]
async fn con_10_16_the_columns_are_known_before_the_first_row() {
    let world = World::new();
    let mut check = world.checker.check_stream(expected());
    assert!(check.columns().is_none());
    let whole = every_type().unwrap();
    let mut pushed = 0;
    while check.columns().is_none() {
        check.push(&whole[pushed..=pushed]).await.unwrap();
        pushed += 1;
    }
    assert!(pushed < whole.len() - END_BYTES);
    let names = |columns: &[ceyx_arrow::ResultColumn]| -> Vec<String> {
        columns.iter().map(|column| column.name.clone()).collect()
    };
    let expected = names(&vector("every-type").columns);
    assert_eq!(names(check.columns().unwrap()), expected);
}

#[tokio::test]
async fn rct_2_5_a_refused_stream_stays_refused() {
    let world = World::new();
    let mut check = world.checker.check_stream(expected());
    let refusal = Err(ReceiptRefusal::Invalid);
    assert_eq!(check.push(b"{\"rows\":").await, refusal);
    for piece in stream().chunks(64) {
        assert_eq!(check.push(piece).await, refusal);
    }
    let receipts = receipts();
    let verdict = check.finish(&receipts).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    assert!(receipts.asked().is_empty());
}

#[tokio::test]
async fn rct_2_3_a_push_left_in_the_middle_never_ends_verified() {
    let world = World::new();
    let whole = stream();
    let mut check = world.checker.check_stream(expected());
    {
        let mut push = check.push(&whole);
        let left = std::future::poll_fn(|context| {
            std::task::Poll::Ready(push.as_mut().poll(context).is_pending())
        });
        assert!(left.await);
    }
    let verdict = check.finish(&receipts()).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
}

#[tokio::test]
async fn prf_3_2_a_message_over_the_memory_of_a_request_ends_the_request() {
    let world = World::new();
    let mut check = world.checker.check_stream(expected());
    let large = "x".repeat(MOST_MESSAGE_BYTES);
    let stream = zones(&[&[(large.as_str(), None)]]).unwrap();
    // Its first bytes say it.
    let verdict = check.push(&stream[..2_048]).await;
    assert_eq!(verdict, Err(ReceiptRefusal::TooLarge));
}
