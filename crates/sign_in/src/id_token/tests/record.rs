//! The record of the person at sign-in (ROL-8.4, SGN-1.2, SGN-3.7, SGN-3.20; test cases 58
//! to 60).

use std::fmt::Write;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Date, PersonDocument, Uuid};
use ceyx_crypto::sha256;
use ceyx_roles::Groups;
use ceyx_storage::person::read_person;
use ceyx_storage::sequence::StepWriter;

use super::memory_store::MemoryStore;
use super::tokens::{NOW_SECONDS, SINGLE_AUDIENCE, VALID};
use super::{ISSUER, NANOSECONDS_PER_SECOND, grants, validated};
use crate::id_token::{SignedInPerson, person_at_sign_in, person_sequence, sign_in_person};

/// The subject of the tokens.
const SUBJECT: &str = "a1b2c3d4-person-0002";

/// The seconds of one day.
const SECONDS_PER_DAY: i64 = 86_400;

/// The grants of the tests: readers are `everyone`.
const READERS: &str = "readers = [\"everyone\"]";

/// The groups of [`VALID`], which give a reader.
fn groups() -> Groups {
    validated(VALID).groups("groups")
}

/// The person of `token`, given a role by the groups of [`VALID`].
fn signed_in(token: &str) -> SignedInPerson {
    person_at_sign_in(&validated(token), groups(), &grants(READERS)).expect("a role")
}

/// The ports of the server that signs people in, its clock at `seconds` after 1970.
struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
}

impl Ports {
    /// The ports at `seconds` after 1970.
    fn at(seconds: i64) -> Self {
        let nanoseconds = i128::from(seconds) * NANOSECONDS_PER_SECOND;
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(nanoseconds)),
            randomness: ScriptedRandomness::new((0..=250).cycle().take(20_000).collect()),
        }
    }

    /// Signs in the person of `token`, with `groups`, keeping their record in `store`.
    async fn sign_in_with(
        &self,
        store: &MemoryStore,
        token: &str,
        groups: Groups,
    ) -> Result<SignedInPerson, Failure> {
        let writer = StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        };
        sign_in_person(&writer, &validated(token), groups, &grants(READERS)).await
    }

    /// Signs in the person of `token`, a reader, keeping their record in `store`.
    async fn keep(&self, store: &MemoryStore, token: &str) -> Result<SignedInPerson, Failure> {
        self.sign_in_with(store, token, groups()).await
    }
}

/// The record of the person of the tokens in `store`.
async fn record_in(store: &MemoryStore) -> Option<PersonDocument> {
    let sequence = person_sequence(signed_in(VALID).identity()).unwrap();
    read_person(store, &sequence)
        .await
        .unwrap()
        .record()
        .cloned()
}

/// The 64 lowercase hexadecimal digits of `bytes`.
fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut digits, byte| {
        write!(digits, "{byte:02x}").unwrap();
        digits
    })
}

#[test]
fn sgn_3_20_the_sequence_of_a_record_is_people_and_the_digest_of_the_pair() {
    let digest = sha256(format!("{ISSUER}\n{SUBJECT}").as_bytes());
    let sequence = person_sequence(signed_in(VALID).identity()).unwrap();
    assert_eq!(
        sequence.as_str(),
        format!("people/{}", hexadecimal(&digest))
    );
}

#[tokio::test]
async fn rol_8_4_the_record_at_sign_in_holds_the_minimum_of_ceyx_person() {
    let store = MemoryStore::default();
    Ports::at(NOW_SECONDS).keep(&store, VALID).await.unwrap();
    let record = record_in(&store).await.expect("a record");
    assert_eq!(record.id.issuer, ISSUER);
    assert_eq!(record.id.subject, SUBJECT);
    assert_eq!(record.name.as_deref(), Some("Ada Example"));
    assert_eq!(record.email.as_deref(), Some("ada@example.invalid"));
    assert_eq!(record.last_sign_in, Date::parse("2027-01-15").unwrap());
    assert_eq!(record.preferences.theme, None);
    assert_eq!(
        (record.favorites, record.pinned, record.recent),
        (None, None, None)
    );
}

#[tokio::test]
async fn sgn_3_7_last_sign_in_is_the_utc_day_of_the_clock() {
    let store = MemoryStore::default();
    let end_of_day = (NOW_SECONDS / SECONDS_PER_DAY + 1) * SECONDS_PER_DAY - 1;
    Ports::at(end_of_day).keep(&store, VALID).await.unwrap();
    let record = record_in(&store).await.unwrap();
    assert_eq!(record.last_sign_in, Date::parse("2027-01-15").unwrap());
    Ports::at(end_of_day + 1).keep(&store, VALID).await.unwrap();
    let record = record_in(&store).await.unwrap();
    assert_eq!(record.last_sign_in, Date::parse("2027-01-16").unwrap());
}

#[tokio::test]
async fn sgn_3_7_test_case_58_a_claim_left_out_removes_the_member() {
    let store = MemoryStore::default();
    let ports = Ports::at(NOW_SECONDS);
    ports.keep(&store, VALID).await.unwrap();
    let later = Ports::at(NOW_SECONDS + 60);
    later.keep(&store, SINGLE_AUDIENCE).await.unwrap();
    let record = record_in(&store).await.unwrap();
    assert_eq!((record.name, record.email), (None, None));
}

#[tokio::test]
async fn sgn_3_20_test_case_59_a_person_in_no_configured_group_leaves_no_record() {
    let store = MemoryStore::default();
    let refused = Ports::at(NOW_SECONDS)
        .sign_in_with(&store, VALID, Groups::default())
        .await;
    assert_eq!(
        refused.map(|person| person.role()),
        Err(Failure::new(ErrorCode::SIGN_NO_ROLE))
    );
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn sgn_3_20_test_case_59_a_second_sign_in_on_one_utc_day_writes_no_step() {
    let store = MemoryStore::default();
    Ports::at(NOW_SECONDS).keep(&store, VALID).await.unwrap();
    let names = store.names();
    assert_eq!(names.len(), 1);
    Ports::at(NOW_SECONDS + 3_600)
        .keep(&store, VALID)
        .await
        .unwrap();
    assert_eq!(store.names(), names);
    Ports::at(NOW_SECONDS + SECONDS_PER_DAY)
        .keep(&store, VALID)
        .await
        .unwrap();
    assert_eq!(store.names().len(), 2);
}

#[tokio::test]
async fn sgn_3_20_test_case_60_a_record_changed_meanwhile_is_read_again() {
    for meddling in [1, 3] {
        let store = MemoryStore::default();
        Ports::at(NOW_SECONDS).keep(&store, VALID).await.unwrap();
        store.meddle_before_next(meddling);
        Ports::at(NOW_SECONDS + SECONDS_PER_DAY)
            .keep(&store, VALID)
            .await
            .unwrap();
        let record = record_in(&store).await.unwrap();
        assert_eq!(record.last_sign_in, Date::parse("2027-01-16").unwrap());
        assert_eq!(record.preferences.patterns, Some(meddling % 2 == 1));
        assert_eq!(store.names().len(), 2 + meddling, "{meddling}");
    }
}

#[tokio::test]
async fn sgn_3_20_test_case_60_four_changes_meanwhile_end_in_no_session() {
    let store = MemoryStore::default();
    Ports::at(NOW_SECONDS).keep(&store, VALID).await.unwrap();
    store.meddle_before_next(4);
    let refused = Ports::at(NOW_SECONDS + SECONDS_PER_DAY)
        .keep(&store, VALID)
        .await;
    assert_eq!(
        refused.map(|person| person.role()),
        Err(Failure::new(ErrorCode::PERSON_STATE_CHANGED))
    );
    let record = record_in(&store).await.unwrap();
    assert_eq!(record.last_sign_in, Date::parse("2027-01-15").unwrap());
}

#[tokio::test]
async fn sgn_1_2_a_failure_of_storage_is_answered_unchanged() {
    let store = MemoryStore::default();
    store.fail_every_create();
    let refused = Ports::at(NOW_SECONDS)
        .keep(&store, VALID)
        .await
        .unwrap_err();
    assert_eq!(refused.code_text(), "CYX_STO_UNAVAILABLE");
    assert!(store.names().is_empty());
}
