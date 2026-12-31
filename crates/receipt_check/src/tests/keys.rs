//! The keys are kept, and read again no more than RCT-2.2 allows.

use std::time::Duration;

use ceyx_accipiter_client::CompactReceipt;
use ceyx_contracts::error::RetryAfterSeconds;

use super::vectors::vector;
use super::world::{FROM, World, key_document, receipt, receipt_of, signed, signs};
use crate::{KeysUnavailable, ReceiptRefusal};

const FROM_FIRST: (&str, &str) = ("accipiter_signs_from", FROM);
const FROM_SECOND: (&str, &str) = ("accipiter_signs_from", "2026-11-28T12:07:00Z");

/// The receipt of the vector `one-row` signed by the second key.
fn by_the_second_key() -> CompactReceipt {
    signed(1, &receipt(&signs(1, &vector("one-row").fingerprint)))
}

/// Both keys, as Accipiter publishes them once the second one signs.
fn both_keys() -> Vec<u8> {
    let until = ("accipiter_signs_until", "2026-11-28T12:07:00Z");
    key_document(&[(1, &[FROM_SECOND]), (0, &[FROM_FIRST, until])])
}

fn unavailable(seconds: u32) -> ReceiptRefusal {
    ReceiptRefusal::KeysUnavailable {
        retry_after: RetryAfterSeconds::at_least_one(seconds),
    }
}

#[tokio::test]
async fn rct_2_2_the_keys_are_read_once_and_kept() {
    let world = World::new();
    assert_eq!(world.published.reads(), 0);
    for _ in 0..5 {
        let receipt = receipt_of(&vector("one-row"), &[]);
        assert!(world.check(receipt).await.is_ok());
        world.clock.advance(Duration::from_hours(1));
    }
    assert_eq!(world.published.reads(), 1);
}

#[tokio::test]
async fn rct_2_2_test_case_5_a_receipt_signed_with_a_new_key_reads_the_keys_once_more() {
    let world = World::new();
    let first = receipt_of(&vector("one-row"), &[]);
    assert!(world.check(first).await.is_ok());
    world.published.answers(Some(Ok(both_keys())));
    world.clock.advance(Duration::from_mins(10));
    for _ in 0..3 {
        assert!(world.check(by_the_second_key()).await.is_ok());
    }
    assert_eq!(world.published.reads(), 2);
}

#[tokio::test]
async fn rct_2_2_a_flood_of_unknown_keys_reads_once_every_30_seconds() {
    let world = World::new();
    assert!(
        world
            .check(receipt_of(&vector("one-row"), &[]))
            .await
            .is_ok()
    );
    // For 90 seconds, ten receipts a second of a key nobody publishes.
    for _ in 0..90 {
        world.clock.advance(Duration::from_secs(1));
        for _ in 0..10 {
            let verdict = world.check(by_the_second_key()).await;
            assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
        }
    }
    assert_eq!(world.published.reads(), 1 + 3);
    // The known key is verified all the while.
    assert!(
        world
            .check(receipt_of(&vector("one-row"), &[]))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn rct_2_2_who_comes_during_a_read_waits_for_it() {
    let world = World::new();
    let result = vector("one-row");
    let receipt = receipt_of(&result, &[]);
    let (first, second, third) = tokio::join!(
        world.check(receipt.clone()),
        world.check(receipt.clone()),
        world.check(receipt),
    );
    assert!(first.is_ok() && second.is_ok() && third.is_ok());
    assert_eq!(world.published.reads(), 1);
}

#[tokio::test]
async fn rct_2_2_test_case_17_without_keys_nothing_is_accepted() {
    let world = World::new();
    world.published.answers(Some(Err(KeysUnavailable)));
    let receipt = || receipt_of(&vector("one-row"), &[]);
    assert_eq!(world.check(receipt()).await, Err(unavailable(30)));
    world.clock.advance(Duration::from_millis(12_500));
    assert_eq!(world.check(receipt()).await, Err(unavailable(18)));
    assert_eq!(world.published.reads(), 1);
    world
        .published
        .answers(Some(Ok(key_document(&[(0, &[FROM_FIRST])]))));
    world.clock.advance(Duration::from_millis(17_500));
    assert!(world.check(receipt()).await.is_ok());
    assert_eq!(world.published.reads(), 2);
}

#[tokio::test]
async fn rct_2_2_an_answer_that_is_no_document_of_keys_gives_none() {
    for answer in [&b"<html>"[..], b"{}", br#"{"keys":"none"}"#] {
        let world = World::with(answer.to_vec());
        let verdict = world.check(receipt_of(&vector("one-row"), &[])).await;
        assert_eq!(verdict, Err(unavailable(30)));
    }
}

#[tokio::test]
async fn rct_2_2_test_case_18_a_kept_key_verifies_when_the_keys_cannot_be_read() {
    let world = World::new();
    assert!(
        world
            .check(receipt_of(&vector("one-row"), &[]))
            .await
            .is_ok()
    );
    world.published.answers(Some(Err(KeysUnavailable)));
    // Old enough to be read again, which fails.
    world.clock.advance(Duration::from_hours(25));
    assert!(
        world
            .check(receipt_of(&vector("one-row"), &[]))
            .await
            .is_ok()
    );
    assert_eq!(world.published.reads(), 2);
    // No kept key verifies this one, and nobody can say whether a newer one does.
    world.clock.advance(Duration::from_secs(10));
    assert_eq!(world.check(by_the_second_key()).await, Err(unavailable(20)));
}

#[tokio::test]
async fn rct_2_2_the_keys_are_read_again_after_24_hours() {
    let world = World::new();
    assert!(
        world
            .check(receipt_of(&vector("one-row"), &[]))
            .await
            .is_ok()
    );
    // Since then the key was revoked, from before the delivery.
    let revoked = ("accipiter_revoked_from", "2026-11-28T12:05:00Z");
    let keys = key_document(&[(0, &[FROM_FIRST, revoked])]);
    world.published.answers(Some(Ok(keys)));
    world.clock.advance(Duration::from_hours(24));
    let verdict = world.check(receipt_of(&vector("one-row"), &[])).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    assert_eq!(world.published.reads(), 2);
}

#[tokio::test]
async fn rct_2_2_prf_4_8_a_read_of_the_keys_ends_after_5_seconds() {
    let world = World::new();
    world.published.answers(None);
    let check = world.check(receipt_of(&vector("one-row"), &[]));
    let clock = async {
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
        world.clock.advance(Duration::from_secs(5));
    };
    let (verdict, ()) = tokio::join!(check, clock);
    assert_eq!(verdict, Err(unavailable(25)));
}
