//! The name and e-mail copied for display only (SGN-3.7; test case 58).

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness};
use ceyx_contracts::generated::Uuid;
use ceyx_storage::person::read_person;
use ceyx_storage::sequence::StepWriter;

use super::display_tokens::{
    EMPTY_NAME_NUMBER_EMAIL, LONGEST_NAME_AND_EMAIL, TOO_LONG_EMAIL_NAME_NOT_NFC,
};
use super::memory_store::MemoryStore;
use super::tokens::VALID;
use super::{after_now, grants, validated};
use crate::id_token::{SignedInPerson, person_at_sign_in, person_sequence, sign_in_person};

/// The grants of the tests: readers are `everyone`.
const READERS: &str = "readers = [\"everyone\"]";

/// The person of `token`, given a role by the groups of [`VALID`].
fn signed_in(token: &str) -> SignedInPerson {
    let groups = validated(VALID).groups("groups");
    person_at_sign_in(&validated(token), groups, &grants(READERS)).expect("a role")
}

#[test]
fn sgn_3_7_name_and_email_are_copied_from_the_claims_of_the_token() {
    let person = signed_in(VALID);
    assert_eq!(person.name(), Some("Ada Example"));
    assert_eq!(person.email(), Some("ada@example.invalid"));
    let longest = signed_in(LONGEST_NAME_AND_EMAIL);
    assert_eq!(longest.name(), Some("Ñ".repeat(200).as_str()));
    assert_eq!(
        longest.email(),
        Some(format!("{}@example.test", "a".repeat(307)).as_str())
    );
}

#[test]
fn sgn_3_7_a_name_or_email_that_is_not_a_text_within_the_limits_is_left_out() {
    let empty = signed_in(EMPTY_NAME_NUMBER_EMAIL);
    assert_eq!((empty.name(), empty.email()), (None, None));
    let refused = signed_in(TOO_LONG_EMAIL_NAME_NOT_NFC);
    assert_eq!((refused.name(), refused.email()), (None, None));
}

#[tokio::test]
async fn sgn_3_7_test_case_58_a_long_email_and_a_name_not_in_nfc_are_not_kept() {
    let store = MemoryStore::default();
    let clock = ManualClock::new(after_now(0, 0));
    let randomness = ScriptedRandomness::new((0..=250).cycle().take(20_000).collect());
    let writer = StepWriter {
        store: &store,
        clock: &clock,
        randomness: &randomness,
        server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
    };
    let groups = validated(VALID).groups("groups");
    let token = validated(TOO_LONG_EMAIL_NAME_NOT_NFC);
    let person = sign_in_person(&writer, &token, groups, &grants(READERS))
        .await
        .expect("signed in");
    let sequence = person_sequence(person.identity()).unwrap();
    let held = read_person(&store, &sequence).await.unwrap();
    let record = held.record().expect("a record");
    assert_eq!((&record.name, &record.email), (&None, &None));
}
