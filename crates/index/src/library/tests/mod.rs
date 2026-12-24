//! The tests of the library in the index (STO-5.2, STO-5.4, STO-5.12, STO-5.16), with a store in
//! memory of their own, one file per part: building from the feeds, the answers, search, what is
//! held in little memory, and the start without a snapshot.

mod answers;
mod building;
mod compact;
mod same_access;
mod search;
pub(crate) mod start;
mod stored_access;

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{ContractName, Identifier, Node, canonical_bytes};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{
    Date, EntryStateDocument, EntryStateSearch, StepBody, Uuid, read_entry_state, read_grants,
    write_entry_state, write_grants,
};
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::removal::{CondemnedContent, end_body};
use ceyx_storage::sequence::{
    ContentName, NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, StepWriter,
    WriteOutcome,
};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use ceyx_storage::tree::{
    Folder, FolderKind, FolderOwner, FolderTrash, TreeChange, apply, read_tree, write_parts,
};

use super::{
    EntryHead, FolderView, Freshness, IndexedEntry, LibraryIndex, TextNameForm, TextPlace, Viewer,
};
use crate::follow::FeedSink;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The feed identity of the server that writes the steps of a test.
const WRITER: &str = "01938f2a-0000-7000-8000-000000000077";

/// A store in memory, which can be made to fail.
#[derive(Default)]
pub(crate) struct MemoryStore(Mutex<BTreeMap<String, Vec<u8>>>, AtomicBool, AtomicBool);

/// The failure of a store that cannot be reached.
fn unreachable_store() -> Failure {
    Failure::retry_after(
        RetryAfterErrorCode::STO_UNAVAILABLE,
        RetryAfterSeconds::new(5).unwrap(),
    )
}

impl MemoryStore {
    /// Makes every read and list fail, or answer again.
    pub(crate) fn fail(&self, failing: bool) {
        self.1.store(failing, Ordering::SeqCst);
    }

    /// Makes every read of content fail, or answer again.
    pub(crate) fn fail_content(&self, failing: bool) {
        self.2.store(failing, Ordering::SeqCst);
    }

    /// Stores `bytes` under `name`, as a step no writer of the test made.
    pub(crate) fn put(&self, name: &str, bytes: Vec<u8>) {
        self.0.lock().unwrap().insert(name.to_owned(), bytes);
    }

    /// Fails when the store was made to fail.
    fn answer(&self) -> Result<(), Failure> {
        if self.1.load(Ordering::SeqCst) {
            Err(unreachable_store())
        } else {
            Ok(())
        }
    }

    /// The number of objects whose name starts with `prefix`.
    pub(crate) fn count(&self, prefix: &str) -> usize {
        self.0
            .lock()
            .unwrap()
            .keys()
            .filter(|name| name.starts_with(prefix))
            .count()
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut objects = self.0.lock().unwrap();
            if objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.answer()?;
            if name.as_str().starts_with("content/") && self.2.load(Ordering::SeqCst) {
                return Err(unreachable_store());
            }
            Ok(self
                .0
                .lock()
                .unwrap()
                .get(name.as_str())
                .map_or(ReadOutcome::Absent, |bytes| {
                    ReadOutcome::Found(bytes.clone())
                }))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.answer()?;
            Ok(self
                .0
                .lock()
                .unwrap()
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect())
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().remove(name.as_str());
            Ok(())
        })
    }
}

/// No content is condemned.
pub(crate) struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The clock and randomness of the writer of a test.
pub(crate) struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
}

impl Ports {
    /// The ports of a test.
    pub(crate) fn new() -> Self {
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(
                (0..200_000_u32)
                    .map(|index| u8::try_from((index * 7 + 13) % 251).unwrap())
                    .collect(),
            ),
        }
    }

    /// Writes a step holding `holding` in `sequence` after `after`.
    pub(crate) async fn write(
        &self,
        store: &MemoryStore,
        sequence: &str,
        after: Option<&Step>,
        holding: StepHolding,
    ) -> Step {
        let writer = StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse(WRITER).unwrap(),
        };
        let step = NewStep {
            holding,
            record_id: None,
            claim: None,
        };
        match writer.write(&name(sequence), after, step).await.unwrap() {
            WriteOutcome::Written(step) => step,
            WriteOutcome::Taken(_) => panic!("the step was taken"),
        }
    }

    /// Writes a state step holding `body` in `sequence` after `after`.
    pub(crate) async fn state(
        &self,
        store: &MemoryStore,
        sequence: &str,
        after: Option<&Step>,
        body: StepBody,
    ) -> Step {
        self.write(store, sequence, after, StepHolding::State(body))
            .await
    }

    /// Ends `sequence` after `after` with `removed` (CON-61).
    pub(crate) async fn remove(&self, store: &MemoryStore, sequence: &str, after: &Step) -> Step {
        let body = end_body(ceyx_contracts::generated::EndReason::Removed).unwrap();
        self.state(store, sequence, Some(after), body).await
    }

    /// Creates the shared folder `id` named `folder_name` at the top of the tree.
    pub(crate) async fn folder(&self, store: &MemoryStore, id: &str, folder_name: &str) -> Step {
        let folder = Folder {
            id: identifier(id),
            name: folder_name.to_owned(),
            parent: None,
            kind: FolderKind::Shared,
            trash: None,
        };
        self.create_folder(store, folder).await
    }

    /// Creates a shared folder, a personal one and one in the trash bin, a step each.
    pub(crate) async fn folders_of_every_kind(&self, store: &MemoryStore) {
        let owner = FolderOwner {
            issuer: "https://login.example.invalid".to_owned(),
            subject: "a1b2c3d4".to_owned(),
        };
        let at = dashboard().changed;
        let shared = Folder {
            id: identifier("f_sales"),
            name: "Sales".to_owned(),
            parent: None,
            kind: FolderKind::Shared,
            trash: None,
        };
        let personal = Folder {
            id: identifier("f_personal"),
            kind: FolderKind::Personal {
                owner: owner.clone(),
                last_used_on: Date::parse("2026-12-10").unwrap(),
            },
            ..shared.clone()
        };
        let trashed = Folder {
            id: identifier("f_old"),
            trash: Some(FolderTrash {
                since: at.clone(),
                until: at,
                from: Some(identifier("f_sales")),
                with: Some(identifier("f_top")),
                by: owner,
            }),
            ..shared.clone()
        };
        for folder in [shared, personal, trashed] {
            self.create_folder(store, folder).await;
        }
    }

    /// Creates `folder` in the tree.
    async fn create_folder(&self, store: &MemoryStore, folder: Folder) -> Step {
        let forms = TextNameForm::new().unwrap();
        let on = read_tree(store, &forms).await.unwrap();
        let change = TreeChange::Create(folder);
        let changed = apply(&on, change, &forms, 10).unwrap();
        let content = write_parts(store, &changed, &NoneCondemned).await.unwrap();
        self.write(store, "folders", changed.after(), content.holding)
            .await
    }
}

/// The sequence `text`.
pub(crate) fn name(text: &str) -> SequenceName {
    SequenceName::new(text).unwrap()
}

/// The identifier `text`.
pub(crate) fn identifier(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// The document of the example `file` of `contract`, read strictly.
fn example(contract: ContractName, file: &str) -> ceyx_contracts::document::ReadDocument {
    let path = format!(
        "{}/../../contracts/examples/{}/{file}",
        env!("CARGO_MANIFEST_DIR"),
        contract.as_str()
    );
    super::read_strict(&std::fs::read(path).unwrap(), contract, 5_000_000, 32).unwrap()
}

/// The entry of the example of a published dashboard, as the test changes it.
pub(crate) fn dashboard() -> EntryStateDocument {
    read_entry_state(&example(
        ContractName::EntryState,
        "published_dashboard.json",
    ))
    .unwrap()
}

/// The entry `id`, named `entry_name`, in `folder`, with the search texts `texts`.
pub(crate) fn entry(
    id: &str,
    entry_name: &str,
    folder: &str,
    texts: &[&str],
) -> EntryStateDocument {
    let mut document = dashboard();
    document.id = identifier(id);
    document.name = entry_name.to_owned();
    document.folder = identifier(folder);
    document.description = None;
    document.tags = None;
    document.uses = None;
    document.search = Some(EntryStateSearch {
        catalog: None,
        texts: Some(texts.iter().map(|text| (*text).to_owned()).collect()),
    });
    document
}

/// The body of a step holding `document`.
pub(crate) fn entry_body(document: &EntryStateDocument) -> StepBody {
    body_of("ceyx.entry_state", write_entry_state(document))
}

/// The body of the grants of the example with two groups.
pub(crate) fn grants_body() -> StepBody {
    let document = read_grants(&example(ContractName::Grants, "two_groups.json")).unwrap();
    body_of("ceyx.grants", write_grants(&document))
}

/// The body of `contract` holding `tree`.
fn body_of(contract: &str, tree: Node) -> StepBody {
    assert!(!canonical_bytes(&tree).is_empty());
    StepBody {
        contract: contract.to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: tree,
    }
}

/// The record `done` of step `number` of `sequence`.
pub(crate) fn done(sequence: &str, number: u64) -> FeedRecord {
    FeedRecord::Done {
        sequence: name(sequence),
        number: StepNumber::new(number).unwrap(),
        outcome: Outcome::Done,
    }
}

/// Hands `records` to `index` as the records of a feed step, then reads what they name.
pub(crate) async fn hand(index: &LibraryIndex, store: &MemoryStore, records: &[FeedRecord]) {
    let place = StepPlace {
        sequence: name("feeds/01938f2a-0000-7000-8000-0000000000bb"),
        number: StepNumber::FIRST,
    };
    index.record(&Uuid::parse(WRITER).unwrap(), &place, records);
    index
        .read_named(store, &TextNameForm::new().unwrap())
        .await
        .unwrap();
}

/// A follower that is up to date, with the announcements of `unsettled` not settled.
#[derive(Default)]
pub(crate) struct Fresh {
    /// The sequences whose announcement is not settled.
    pub(crate) unsettled: Vec<SequenceName>,
}

impl Freshness for Fresh {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, sequence: &SequenceName) -> bool {
        self.unsettled.contains(sequence)
    }
}

/// A follower that is behind (STO-5.10).
pub(crate) struct Behind;

impl Freshness for Behind {
    fn behind(&self) -> Result<(), Failure> {
        Err(Failure::retry_after(
            RetryAfterErrorCode::STO_INDEX_BEHIND,
            RetryAfterSeconds::new(2).unwrap(),
        ))
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// A person who may view what is outside `hidden_folders`, and for whom the texts of `search`
/// at `removed_texts` do not count.
#[derive(Default)]
pub(crate) struct Person {
    /// The folders the person may not view.
    pub(crate) hidden_folders: Vec<&'static str>,
    /// The positions of `search.texts` Delivery removes for the person.
    pub(crate) removed_texts: Vec<usize>,
}

impl Viewer for Person {
    fn may_view(&self, entry: &EntryHead, _: &FolderView) -> bool {
        !self.hidden_folders.contains(&entry.folder.as_str())
    }

    fn counts_text(&self, _: &EntryHead, place: TextPlace) -> bool {
        !matches!(place, TextPlace::Search(at) if self.removed_texts.contains(&at))
    }
}

/// The ids of `entries`, in their order.
pub(crate) fn ids(entries: &[IndexedEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.id.as_str()).collect()
}

/// Whether `failure` has the code `code`.
pub(crate) fn has_code(failure: &Failure, code: &str) -> bool {
    failure.code_text() == code
}
