//! The signature, and the time in which its key signs (RCT-2.1).

use ceyx_accipiter_client::CompactReceipt;
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::canonical_bytes;
use ceyx_crypto::{SignedContent, public_key_set, sign_compact_jws};

use super::vectors::vector;
use super::world::{FROM, World, key, key_document, receipt, receipt_of, signed, signs, text};
use crate::ReceiptRefusal;
use crate::published_keys::{NotVerified, PublishedKeys};

/// The receipt that Accipiter signed and the keys it published with it.
const SIGNED: &str = include_str!("accipiter/receipt.jws");
const KEYS: &str = include_str!("accipiter/keys.json");

#[test]
fn rct_2_1_the_receipt_accipiter_publishes_is_verified_with_the_keys_it_publishes() {
    let keys = PublishedKeys::read(KEYS.as_bytes()).unwrap();
    let receipt = keys.verify(SIGNED.trim_end()).unwrap();
    // 2026-11-28T12:07:41.002000Z.
    let delivered_at = WallTime::from_unix_nanoseconds(1_795_867_661_002_000_000);
    assert_eq!(receipt.delivered_at, delivered_at);
    let nobody = PublishedKeys::default().verify(SIGNED.trim_end());
    assert_eq!(nobody, Err(NotVerified::UnknownKey));
}

#[tokio::test]
async fn rct_2_1_a_receipt_signed_by_another_key_is_refused() {
    // It names the published key, and carries one of its own that would verify it.
    let world = World::new();
    let whole = receipt_of(&vector("one-row"), &[]).0;
    let other = signed(1, &receipt(&signs(1, &vector("one-row").fingerprint))).0;
    let (content, _) = whole.rsplit_once('.').unwrap();
    let (_, signature) = other.rsplit_once('.').unwrap();
    let forged = CompactReceipt(format!("{content}.{signature}"));
    assert_eq!(world.check(forged).await, Err(ReceiptRefusal::Invalid));
}

#[tokio::test]
async fn rct_2_1_what_is_signed_as_something_else_is_no_receipt() {
    let world = World::new();
    let payload = receipt(&signs(1, &vector("one-row").fingerprint));
    let other = sign_compact_jws(&key(0), SignedContent::DayDigest, &payload).unwrap();
    let verdict = world.check(CompactReceipt(other)).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    for no_jws in ["", "a.b.c", "eyJhbGciOiJFZERTQSJ9.e30.c2ln"] {
        let verdict = world.check(CompactReceipt(no_jws.to_owned())).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{no_jws}");
    }
}

#[tokio::test]
async fn rct_2_1_test_case_13_a_receipt_delivered_while_its_key_was_not_in_force_is_refused() {
    let delivered = "2026-11-28T12:07:41.002000Z";
    let just_after = "2026-11-28T12:07:41.002001Z";
    let from = ("accipiter_signs_from", FROM);
    let cases: [(&[_], bool); 9] = [
        (&[from], true),
        (&[("accipiter_signs_from", delivered)], true),
        (&[("accipiter_signs_from", just_after)], false),
        (&[from, ("accipiter_signs_until", just_after)], true),
        (&[from, ("accipiter_signs_until", delivered)], true),
        (&[from, ("accipiter_revoked_from", just_after)], true),
        (&[from, ("accipiter_revoked_from", delivered)], false),
        (&[], false),
        (&[from, ("accipiter_revoked_from", "yesterday")], false),
    ];
    for (instants, accepted) in cases {
        let world = World::with(key_document(&[(0, instants)]));
        let verdict = world.check(receipt_of(&vector("one-row"), &[])).await;
        if accepted {
            assert!(verdict.is_ok(), "{instants:?}: {verdict:?}");
        } else {
            assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{instants:?}");
        }
    }
}

#[tokio::test]
async fn rct_2_1_test_case_27_the_end_of_a_key_does_not_count_before_or_after_its_revocation() {
    // While Accipiter restarts with a new key both sign: only a revocation ends one.
    let (early, late) = ("2026-11-28T12:05:00Z", "2026-11-29T00:00:00Z");
    for (until, revoked, accepted) in [
        (early, None, true),
        (early, Some(late), true),
        (late, Some(early), false),
        (early, Some(early), false),
    ] {
        let mut instants = vec![
            ("accipiter_signs_from", FROM),
            ("accipiter_signs_until", until),
        ];
        instants.extend(revoked.map(|revoked| ("accipiter_revoked_from", revoked)));
        let world = World::with(key_document(&[(0, &instants)]));
        let verdict = world.check(receipt_of(&vector("one-row"), &[])).await;
        assert_eq!(verdict.is_ok(), accepted, "{instants:?}: {verdict:?}");
    }
}

#[tokio::test]
async fn rct_1_2_the_receipt_is_handed_over_byte_for_byte() {
    let world = World::new();
    let receipt = receipt_of(&vector("one-row"), &[("model", text("mh-\u{e9}"))]);
    let verified = world.check(receipt.clone()).await.unwrap();
    assert_eq!(verified.receipt(), &receipt);
}

#[tokio::test]
async fn rct_2_1_a_key_without_its_time_verifies_nothing() {
    let world = World::with(canonical_bytes(&public_key_set(&[key(0)])));
    let verdict = world.check(receipt_of(&vector("one-row"), &[])).await;
    assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
}
