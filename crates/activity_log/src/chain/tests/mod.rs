//! The tests of the chain writer (STO-2.3, STO-8.1, STO-8.3, STO-8.6, CON-15.4, CON-15.11,
//! CON-41.1), on a store in memory with a manual clock and scripted randomness.

mod closing;
mod day_close;
mod dropped;
pub(crate) mod memory_store;
pub(crate) mod slow_store;
mod writing;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, DocumentLimits, MaxDepth, MaxDocumentBytes,
    Node, canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityGroupDocument, ActivityRecordAct, ActivityRecordActing, ActivityRecordActingKind,
    ActivityRecordContract, ActivityRecordDocument, ActivityRecordDoor, ActivityRecordOutcome,
    ActivityRecordPersonIdentity, Identity, Instant, StepDocument, StepKind, Uuid,
    read_activity_group, read_activity_record, write_activity_record,
};
use ceyx_crypto::sha256;
use ceyx_storage::sequence::{SequenceName, StepNumber, StepRead, StepWriter, read_step};
use ceyx_storage::store::ObjectStore;
use ceyx_text::normalization::is_nfc;

pub(crate) use memory_store::MemoryStore;

/// 2026-06-30T10:00:00Z in nanoseconds since 1970.
const JUNE_30: i128 = 1_782_813_600_000_000_000;

/// 2026-07-01T00:00:05Z in nanoseconds since 1970.
const JULY_1: i128 = 1_782_864_005_000_000_000;

/// The feed identity of the test server.
const SERVER: &str = "01938f2a-0000-7000-8000-000000000001";

/// The clock and randomness ports of one test server.
pub(crate) struct Ports {
    /// The clock, on 2026-06-30 until a test moves it.
    pub(crate) clock: ManualClock,
    /// The randomness.
    pub(crate) randomness: ScriptedRandomness,
}

impl Ports {
    /// The ports of a server whose randomness starts from `seed`.
    pub(crate) fn new(seed: u32) -> Self {
        let bytes = (0..400_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(JUNE_30)),
            randomness: ScriptedRandomness::new(bytes),
        }
    }

    /// Moves the clock to 2026-07-01.
    pub(crate) fn to_july_1(&self) {
        self.clock
            .set_wall_time(WallTime::from_unix_nanoseconds(JULY_1));
    }

    /// The step writer of the test server on `store`.
    pub(crate) fn steps<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: server(),
        }
    }
}

/// The feed identity of the test server.
pub(crate) fn server() -> Uuid {
    Uuid::parse(SERVER).unwrap()
}

/// The chain of the test server on `day`.
pub(crate) fn chain_of(day: &str) -> SequenceName {
    SequenceName::new(&format!("activity/{day}/{SERVER}")).unwrap()
}

/// The object name of step `number` of the chain of `day`.
pub(crate) fn step_name(day: &str, number: u64) -> String {
    chain_of(day)
        .step_object(StepNumber::new(number).unwrap())
        .unwrap()
        .as_str()
        .to_owned()
}

/// The sign-in record of person `number`, given as an act's module gives it: no `previous`.
pub(crate) fn sign_in(number: usize) -> ActivityRecordDocument {
    ActivityRecordDocument {
        act: ActivityRecordAct::SignIn,
        actor: ActivityRecordActing {
            command: None,
            kind: ActivityRecordActingKind::Person,
            person: Some(ActivityRecordPersonIdentity {
                issuer: "https://login.example.invalid/tenant".to_owned(),
                subject: format!("person-{number:06}"),
            }),
            server: None,
        },
        after: None,
        at: Instant::parse("2026-06-30T10:00:00.000Z").unwrap(),
        before: None,
        chains: None,
        contract: ActivityRecordContract::CeyxActivityRecord,
        contract_version: "1.0.0".to_owned(),
        count: None,
        door: ActivityRecordDoor::Browser,
        error: None,
        object: None,
        outcome: ActivityRecordOutcome::Done,
        previous: None,
        program: None,
        receipts: None,
        record_id: Uuid::parse("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a20").unwrap(),
        request_id: Uuid::parse("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a21").unwrap(),
        signature: None,
    }
}

/// `count` sign-in records.
pub(crate) fn sign_ins(count: usize) -> Vec<ActivityRecordDocument> {
    (0..count).map(sign_in).collect()
}

/// The identity of the canonical bytes `bytes` (CON-1.5).
pub(crate) fn identity_of_bytes_for_tests(bytes: &[u8]) -> Identity {
    Identity::parse(DocumentIdentity::of(bytes, &sha256).as_str()).unwrap()
}

/// The identity of `record` (CON-1.5).
pub(crate) fn identity(record: &ActivityRecordDocument) -> Identity {
    let bytes = canonical_bytes(&write_activity_record(record));
    Identity::parse(DocumentIdentity::of(&bytes, &sha256).as_str()).unwrap()
}

/// The limits of a step and its body.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(5_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    }
}

/// The body of `step` read strictly as a `ceyx.activity_group`, with its canonical size, after
/// checking that the step is a `change`; each record is also read strictly on its own as a
/// `ceyx.activity_record` (CON-41.1).
pub(crate) fn group_of(step: &StepDocument) -> (ActivityGroupDocument, usize) {
    assert_eq!(step.kind, StepKind::Change);
    let body = canonical_bytes(&step.body.as_ref().unwrap().as_read);
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        &body,
        ContractName::ActivityGroup,
        &versions,
        limits(),
        &is_nfc,
    )
    .unwrap();
    let group = read_activity_group(&read).unwrap();
    for record in &group.records {
        let bytes = canonical_bytes(&write_activity_record(record));
        let read = read_document(
            &bytes,
            ContractName::ActivityRecord,
            &versions,
            limits(),
            &is_nfc,
        )
        .unwrap();
        assert_eq!(&read_activity_record(&read).unwrap(), record);
    }
    (group, body.len())
}

/// Every step of the chain of `day`, from step 1 to the first absent one.
pub(crate) async fn steps_of(store: &dyn ObjectStore, day: &str) -> Vec<StepDocument> {
    let chain = chain_of(day);
    let mut steps = Vec::new();
    let mut number = StepNumber::FIRST;
    while let StepRead::Found(step) = read_step(store, &chain, number).await.unwrap() {
        steps.push(step.document().clone());
        number = number.next().unwrap();
    }
    steps
}

/// The records of every step of the chain of `day`, step by step.
pub(crate) async fn groups_of(
    store: &dyn ObjectStore,
    day: &str,
) -> Vec<Vec<ActivityRecordDocument>> {
    steps_of(store, day)
        .await
        .iter()
        .map(|step| group_of(step).0.records)
        .collect()
}

/// Checks that every record of `records` after the first names the one before it.
pub(crate) fn assert_linked(records: &[ActivityRecordDocument]) {
    for pair in records.windows(2) {
        assert_eq!(pair[1].previous.as_ref(), Some(&identity(&pair[0])));
    }
}

/// The code of `failure`.
pub(crate) fn code(failure: Option<&Failure>) -> Option<&'static str> {
    failure.map(Failure::code_text)
}

/// A text node of `length` characters `a`.
pub(crate) fn text_of(length: usize) -> Node {
    Node::Text("a".repeat(length))
}
