//! Every writer of 0.1.0, run through the public API on one store (STO-10.2): the proof, a
//! content object, the steps of a sequence, a draft saved twice and a feed started, written and
//! left.

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::DocumentIdentity;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, EditDocument, EditPersonIdentity, EditStoredDoor, Identity, Instant, Uuid,
};
use ceyx_crypto::sha256;
use ceyx_storage::draft::{ApplyEdit, Author, Draft, SaveOutcome, read_draft, save_edit};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Notice, Version};
use ceyx_storage::sequence::{
    NewStep, SequenceName, StepHolding, StepNumber, StepWriter, WriteOutcome, write_content,
};
use ceyx_storage::store::{ObjectStore, prove_store};

use super::documents::{Documents, personal_text};

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The sequence of the dashboard of the tests.
pub const DASHBOARD_SEQUENCE: &str = "dashboards/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b20";

/// The sequence of the draft of the tests.
pub const DRAFT_SEQUENCE: &str = "drafts/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b10";

/// The feed identity of the server of the tests, as its steps name it.
const SERVER: &str = "01938f2a-0000-7000-8000-000000000001";

/// Applying an edit for the tests: the version with the edit's `note` as its name.
struct NoteAsName;

impl ApplyEdit for NoteAsName {
    fn apply(
        &self,
        version: &DashboardDocument,
        edit: &EditDocument,
    ) -> Result<DashboardDocument, Failure> {
        Ok(DashboardDocument {
            name: edit.note.clone().unwrap_or_default(),
            ..version.clone()
        })
    }
}

/// The clock and randomness of the server of the tests.
struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
}

impl Ports {
    /// The ports of the server of the tests.
    fn new() -> Self {
        let bytes = (0..60_000_u32)
            .map(|index| u8::try_from((index * 7 + 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
        }
    }

    /// The step writer of the server on `store`.
    fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse(SERVER).unwrap(),
        }
    }
}

/// Runs every writer of 0.1.0 on `store` with `documents`, each of which must succeed.
pub async fn run_every_writer(store: &dyn ObjectStore, documents: &Documents) {
    let ports = Ports::new();
    prove_store(store, &ports.clock, &ports.randomness)
        .await
        .unwrap();
    write_content(store, documents.dashboard_bytes.clone(), 0)
        .await
        .unwrap();
    write_dashboard_steps(store, &ports, documents).await;
    save_draft_twice(store, &ports, documents).await;
    write_feed(store, &ports).await;
}

/// Writes two steps of the dashboard's sequence, each its whole state.
async fn write_dashboard_steps(store: &dyn ObjectStore, ports: &Ports, documents: &Documents) {
    let writer = ports.writer(store);
    let sequence = SequenceName::new(DASHBOARD_SEQUENCE).unwrap();
    let step = || NewStep {
        holding: StepHolding::State(documents.dashboard_body.clone()),
        record_id: None,
        claim: None,
    };
    let WriteOutcome::Written(first) = writer.write(&sequence, None, step()).await.unwrap() else {
        panic!("taken");
    };
    let second = writer.write(&sequence, Some(&first), step()).await.unwrap();
    assert!(matches!(second, WriteOutcome::Written(_)));
}

/// Saves the edit twice in a new draft of the dashboard: the first with its restore point, so
/// that both steps carry a snapshot (STO-6.1).
async fn save_draft_twice(store: &dyn ObjectStore, ports: &Ports, documents: &Documents) {
    let first_version = write_content(store, documents.dashboard_bytes.clone(), 0)
        .await
        .unwrap();
    let draft = Draft {
        sequence: SequenceName::new(DRAFT_SEQUENCE).unwrap(),
        first_version,
    };
    let author = Author {
        person: EditPersonIdentity {
            issuer: "https://id.example.org".to_owned(),
            subject: personal_text(),
        },
        door: EditStoredDoor::Program,
        client: Some(personal_text()),
    };
    let writer = ports.writer(store);
    let mut held = read_draft(store, &draft, &NoteAsName).await.unwrap();
    for _ in 0..2 {
        let outcome = save_edit(&writer, &draft, &held, &documents.edit, &author, false, 0)
            .await
            .unwrap();
        let SaveOutcome::Saved(step) = outcome else {
            panic!("taken");
        };
        let version = NoteAsName.apply(held.version(), &documents.edit).unwrap();
        held = held.after_save(step, version).unwrap();
    }
    let reread = read_draft(store, &draft, &NoteAsName).await.unwrap();
    assert_eq!(reread, held);
}

/// Starts the feed of the server, writes a record of each kind a server writes, and leaves.
async fn write_feed(store: &dyn ObjectStore, ports: &Ports) {
    let version = || Version::parse("0.1.0").unwrap();
    let mut feed = FeedWriter::start(store, &ports.clock, &ports.randomness, version())
        .await
        .unwrap();
    let dashboard = SequenceName::new(DASHBOARD_SEQUENCE).unwrap();
    let draft = SequenceName::new(DRAFT_SEQUENCE).unwrap();
    let session = DocumentIdentity::of(personal_text().as_bytes(), &sha256);
    let session = Identity::parse(session.as_str()).unwrap();
    let records = vec![
        FeedRecord::Announcement {
            sequence: dashboard.clone(),
            number: StepNumber::new(3).unwrap(),
        },
        FeedRecord::Notice(Notice::DraftStep {
            sequence: draft.clone(),
            number: StepNumber::new(2).unwrap(),
        }),
        FeedRecord::Notice(Notice::Presence {
            draft,
            session,
            at: Instant::parse("2026-12-10T09:00:12.500Z").unwrap(),
        }),
    ];
    let report = feed.write(records).await;
    assert_eq!((report.written, report.failure), (3, None));
    feed.leave().await.unwrap();
}
