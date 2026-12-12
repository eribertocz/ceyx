//! The tests of drafts (STO-6, CON-5.22), with the fake store of the sequences, one file per
//! part: saving, reading and keeping current, and finding a key.

#[path = "../../sequence/tests/fake_store.rs"]
#[expect(
    dead_code,
    reason = "the scripted creates and lists of the fake store serve only the tests of sequences"
)]
#[expect(
    clippy::duplicate_mod,
    reason = "the items of the fake store are visible only to the tests of sequences, and its \
              file is not this issue's to change: the drafts use the same file (#116)"
)]
mod fake_store;
mod key;
mod read;
mod save;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, DocumentLimits, MaxDepth, MaxDocumentBytes,
    Node, canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, EditDocument, EditPersonIdentity, EditStoredDoor, Uuid, read_edit,
};
use ceyx_crypto::sha256;
use ceyx_text::normalization::is_nfc;

use super::documents::{stored_edit_of, version_bytes};
use super::{ApplyEdit, Author, Draft, HeldDraft, SaveOutcome, read_draft, save_edit};
use crate::sequence::{
    SequenceName, Step, StepNumber, StepRead, StepWriter, read_step, write_content,
};
use crate::store::ObjectStore;
use fake_store::FakeStore;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The published example used as the first version of every draft of the tests.
const FIRST_VERSION: &str = "../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json";

/// The sequence of the draft of the tests.
const SEQUENCE: &str = "drafts/d_7k2m";

/// Applying an edit for the tests: the version with the edit's `note` as its name.
pub(super) struct NoteAsName;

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

/// The clock and randomness ports and the feed identity of one test server.
pub(super) struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The feed identity.
    server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    pub(super) fn new(seed: u32) -> Self {
        let bytes = (0..60_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{seed:012}")).unwrap(),
        }
    }

    /// The writer of this server on `store`.
    pub(super) fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }
}

/// The draft of the tests, its first version written in `store`.
pub(super) async fn new_draft(store: &dyn ObjectStore) -> Draft {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIRST_VERSION);
    let read = read_document(
        &std::fs::read(path).unwrap(),
        ContractName::Dashboard,
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits(2_000_000, 24),
        &is_nfc,
    )
    .unwrap();
    let bytes = canonical_bytes(read.tree());
    Draft {
        sequence: SequenceName::new(SEQUENCE).unwrap(),
        first_version: write_content(store, bytes, 0).await.unwrap(),
    }
}

/// The limits of `bytes` and `depth`.
pub(super) fn limits(bytes: u64, depth: u32) -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes).unwrap(),
        depth: MaxDepth::new(depth).unwrap(),
    }
}

/// What an edit of the tests carries besides its note.
#[derive(Default)]
pub(super) struct Extra<'a> {
    /// Its `key`.
    pub(super) key: Option<&'a str>,
    /// Its `restore_point`.
    pub(super) restore_point: Option<&'a str>,
    /// Its `mode`.
    pub(super) mode: Option<&'a str>,
}

/// An edit made on `version` with `note`, read strictly as a door would.
pub(super) fn edit(version: &DashboardDocument, note: &str, extra: &Extra<'_>) -> EditDocument {
    let base = DocumentIdentity::of(&version_bytes(version), &sha256);
    let mut properties = vec![
        ("contract", Node::Text("ceyx.edit".to_owned())),
        ("contract_version", Node::Text("1.0.0".to_owned())),
        ("dashboard", Node::Text("d_7k2m".to_owned())),
        ("base", Node::Text(base.as_str().to_owned())),
        ("note", Node::Text(note.to_owned())),
        (
            "operations",
            Node::List(vec![Node::Object(vec![
                ("do".to_owned(), Node::Text("set_dashboard".to_owned())),
                ("description".to_owned(), Node::Text(note.to_owned())),
            ])]),
        ),
    ];
    let optional = [
        ("key", extra.key),
        ("restore_point", extra.restore_point),
        ("mode", extra.mode),
    ];
    for (name, value) in optional {
        if let Some(value) = value {
            properties.push((name, Node::Text(value.to_owned())));
        }
    }
    let tree = Node::Object(
        properties
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    );
    let read = read_document(
        &canonical_bytes(&tree),
        ContractName::Edit,
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits(4_000_000, 28),
        &is_nfc,
    )
    .unwrap();
    read_edit(&read).unwrap()
}

/// An author through the door `program`.
pub(super) fn program_author() -> Author {
    Author {
        person: EditPersonIdentity {
            issuer: "https://id.example.org".to_owned(),
            subject: "5f1c9a2e".to_owned(),
        },
        door: EditStoredDoor::Program,
        client: Some("Planning assistant".to_owned()),
    }
}

/// Saves the edit `note` with `extra` on `held` with `ports`, which must succeed, and answers
/// the draft after it.
pub(super) async fn save(
    store: &dyn ObjectStore,
    ports: &Ports,
    draft: &Draft,
    held: HeldDraft,
    note: &str,
    extra: &Extra<'_>,
    restore_point_before: bool,
) -> HeldDraft {
    let edit = edit(held.version(), note, extra);
    let writer = ports.writer(store);
    let outcome = save_edit(
        &writer,
        draft,
        &held,
        &edit,
        &program_author(),
        restore_point_before,
        0,
    )
    .await
    .unwrap();
    let SaveOutcome::Saved(step) = outcome else {
        panic!("taken");
    };
    let version = NoteAsName.apply(held.version(), &edit).unwrap();
    held.after_save(step, version).unwrap()
}

/// Saves `count` edits noted `edit 1`, `edit 2` and so on after `held`, and answers the draft
/// after them.
pub(super) async fn save_many(
    store: &dyn ObjectStore,
    ports: &Ports,
    draft: &Draft,
    held: HeldDraft,
    count: u64,
) -> HeldDraft {
    let mut held = held;
    let first = held.last().map_or(1, |step| step.number().get() + 1);
    for number in first..first + count {
        let note = format!("edit {number}");
        held = save(store, ports, draft, held, &note, &Extra::default(), false).await;
    }
    held
}

/// The draft as `store` holds it, read with [`NoteAsName`].
pub(super) async fn read(store: &dyn ObjectStore, draft: &Draft) -> HeldDraft {
    read_draft(store, draft, &NoteAsName).await.unwrap()
}

/// Step `number` of `draft`, which must exist.
pub(super) async fn step(store: &dyn ObjectStore, draft: &Draft, number: u64) -> Step {
    let number = StepNumber::new(number).unwrap();
    let StepRead::Found(step) = read_step(store, &draft.sequence, number).await.unwrap() else {
        panic!("absent");
    };
    step
}

/// The stored edit of step `number` of `draft`.
pub(super) async fn stored(store: &dyn ObjectStore, draft: &Draft, number: u64) -> EditDocument {
    stored_edit_of(&step(store, draft, number).await).unwrap()
}

/// The names of the objects of `store` that start with `prefix`.
fn names_under(store: &FakeStore, prefix: &str) -> Vec<String> {
    store
        .names()
        .into_iter()
        .filter(|name| name.starts_with(prefix))
        .collect()
}
