//! The tests of the versions of an entry (CON-16.6, CON-16.7, CON-48.6, CON-62.7, CON-68, ROL-5,
//! EXP-7.11), over the world of the folder tests. No edit is saved in 0.5.0, so a draft of another
//! content is a state the test writes.

mod acts;
mod at_once;
mod files;
mod histories;
mod limits;

use std::sync::{Arc, Mutex};

use ceyx_accipiter_client::{CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope};
use ceyx_activity_log::read::{Filters, read_page};
use ceyx_archive::{Entry, write_archive};
use ceyx_contracts::document::{Identifier, Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordDocument, DashboardDocument, EditDocument, EntryDocument,
    EntryStateDocument, EntryStateDraft, Identity,
};
use ceyx_delivery::{Catalog, CatalogFuture, CatalogOfPerson};
use ceyx_roles::{Level, Person};
use ceyx_storage::draft::ApplyEdit;
use ceyx_storage::sequence::{NewStep, StepHolding, WriteOutcome, write_content};
use ceyx_text::collation::InterfaceLanguage;

use super::{Definition, PublishCheck, VersionAct, VersionPorts, VersionRequest, run_version_act};
use crate::entry::tests::{NoUses, folder};
use crate::entry::{content_of, entry_body, entry_sequence, read_entry};
use crate::folder::FolderActs;
use crate::folder::tests::{Someone, World};
use crate::import::{ImportRequest, ImportSlots, run_import};

/// The example dashboard of one tab: it names `SALES` and `STORE.REGION`.
pub(super) const PLAIN: &str =
    include_str!("../../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json");

/// The items the example names.
pub(super) const EVERY: [&str; 2] = ["SALES", "STORE.REGION"];

/// The catalog that holds the items `references`.
pub(super) fn catalog(references: &[&str]) -> Arc<Catalog> {
    let item = |reference: &&str| CatalogItem {
        kind: if reference.contains('.') {
            CatalogItemKind::Field
        } else {
            CatalogItemKind::Metric
        },
        reference: (*reference).to_owned(),
        id: None,
        label: None,
        unit: None,
        as_read: Node::Object(Vec::new()),
    };
    Arc::new(Catalog {
        identity: CatalogIdentity {
            version: "acc-cat1:4f2a".to_owned(),
            permissions: PermissionScope::Fingerprint("all".to_owned()),
        },
        items: references.iter().map(item).collect(),
        as_read: Node::Object(Vec::new()),
    })
}

/// What is around the library in a test.
pub(super) struct Around {
    /// The catalog of everyone, or the failure of asking for it.
    pub(super) catalog: Result<Option<Arc<Catalog>>, Failure>,
    /// Whether the check passes.
    pub(super) passes: bool,
    /// The entry and the version of each check asked.
    pub(super) checked: Mutex<Vec<(Identifier, Identity)>>,
}

impl Default for Around {
    fn default() -> Self {
        Self {
            catalog: Ok(Some(catalog(&EVERY))),
            passes: true,
            checked: Mutex::default(),
        }
    }
}

impl CatalogOfPerson for Around {
    fn catalog<'a>(&'a self, _: &'a Person, _: InterfaceLanguage) -> CatalogFuture<'a> {
        Box::pin(std::future::ready(self.catalog.clone()))
    }

    fn changed(&self, _: &Person) {}
}

impl PublishCheck for Around {
    fn publishable(
        &self,
        entry: &Identifier,
        (identity, definition): (&Identity, &Definition),
        _: Option<&Catalog>,
    ) -> Result<bool, Failure> {
        let digest = ceyx_crypto::sha256(&definition.bytes());
        let name = ceyx_storage::sequence::ContentName::new(digest, 0)?;
        let own = format!("sha256:{}", content_of(&name)?.sha256);
        assert_eq!(
            identity.as_str(),
            own,
            "the version checked is the one named"
        );
        let mut checked = self.checked.lock().unwrap();
        checked.push((entry.clone(), identity.clone()));
        Ok(self.passes)
    }
}

/// Applying an edit for the tests: its `note` is the name of the version.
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

impl Around {
    /// The ports of the versions.
    pub(super) fn ports(&self) -> VersionPorts<'_> {
        VersionPorts {
            edits: &NoteAsName,
            catalogs: self,
            language: InterfaceLanguage::English,
        }
    }
}

/// A dashboard file of `members`.
pub(super) fn file(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut entries: Vec<Entry> = members
        .iter()
        .map(|(name, bytes)| Entry {
            name: (*name).to_owned(),
            bytes: bytes.to_vec(),
        })
        .collect();
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    write_archive(std::io::Cursor::new(Vec::new()), &entries)
        .unwrap()
        .into_inner()
}

/// Imports the file `bytes` into `into` as the administrator.
pub(super) async fn import(world: &World, bytes: &[u8], into: &Identifier) -> EntryDocument {
    let request = ImportRequest {
        file: bytes,
        folder: Some(into),
    };
    let admin = Someone::administrator();
    let slots = ImportSlots::new(2);
    let imported = run_import(world.acts(), &admin.requester(), &slots, request, &NoUses).await;
    imported.unwrap_or_else(|refused| panic!("{refused:?}"))
}

/// The folder `Sales`, which the group `sales` edits and `bi-readers` views, and an entry in it
/// imported from the example.
pub(super) async fn imported(world: &World) -> (Identifier, Identifier) {
    let grants = [("sales", Level::Edit), ("bi-readers", Level::View)];
    let sales = folder(world, "Sales", &grants).await;
    let entry = import(
        world,
        &file(&[("dashboard.json", PLAIN.as_bytes())]),
        &sales,
    )
    .await;
    (sales, entry.id)
}

/// An author who edits the folder of [`imported`].
pub(super) fn author() -> Someone {
    Someone::author("ana", &["sales"])
}

/// The state of `entry` in storage and its identity.
pub(super) async fn stored(world: &World, entry: &Identifier) -> (EntryStateDocument, Identity) {
    let stored = read_entry(world.store, entry).await.unwrap().unwrap();
    (stored.state, stored.identity)
}

/// The identity of the published version of `state`.
pub(super) fn published_of(state: &EntryStateDocument) -> Option<String> {
    let published = state.published.as_ref();
    published.map(|published| format!("sha256:{}", published.content.sha256))
}

/// The identity of the draft of `entry`, as its author reads it: the published version when there is
/// no other.
pub(super) async fn draft_of(world: &World, entry: &Identifier) -> Identity {
    let (state, _) = stored(world, entry).await;
    let content = state
        .draft
        .map_or(state.first_version, |draft| draft.content);
    Identity::parse(&format!("sha256:{}", content.sha256)).unwrap()
}

/// Writes `state` as the next step of its entry, by no act.
pub(super) async fn write_state(world: &World, state: &EntryStateDocument) {
    let last = read_entry(world.store, &state.id)
        .await
        .unwrap()
        .unwrap()
        .last;
    let step = NewStep {
        holding: StepHolding::State(entry_body(state).unwrap()),
        record_id: None,
        claim: None,
    };
    let sequence = entry_sequence(&state.id).unwrap();
    let written = world.writer.write(&sequence, Some(&last), step).await;
    assert!(matches!(written.unwrap(), WriteOutcome::Written(_)));
}

/// Makes the draft of `entry` the example named `name`, as 0.10.0 will by an edit, and answers its
/// identity.
pub(super) async fn redraft(world: &World, entry: &Identifier, name: &str) -> Identity {
    let (mut state, _) = stored(world, entry).await;
    let text = PLAIN
        .replace("Sales 2026", name)
        .replace("d_7k2m", entry.as_str());
    let limits = ceyx_contracts::document::DocumentLimits {
        bytes: ceyx_contracts::document::MaxDocumentBytes::new(2_000_000).unwrap(),
        depth: ceyx_contracts::document::MaxDepth::new(24).unwrap(),
    };
    let node = ceyx_contracts::document::read_open_json_object(text.as_bytes(), limits).unwrap();
    let content = write_content(world.store, canonical_bytes(&node), 0).await;
    state.draft = Some(EntryStateDraft {
        after: SafeInteger::new(0).unwrap(),
        at: state.changed.clone(),
        by: state.created.by.clone(),
        content: content_of(&content.unwrap()).unwrap(),
    });
    write_state(world, &state).await;
    draft_of(world, entry).await
}

/// `act` on the current state of `entry` by `who` with `acts`.
pub(super) async fn act_with(
    (world, acts, around): (&World, FolderActs<'static>, &Around),
    who: &Someone,
    entry: &Identifier,
    act: VersionAct,
) -> Result<EntryDocument, Failure> {
    let request = VersionRequest {
        entry: entry.clone(),
        on: stored(world, entry).await.1,
        act,
    };
    let ports = (around.ports(), around as &dyn PublishCheck);
    run_version_act(acts, &who.requester(), &request, &NoUses, ports).await
}

/// `act` on the current state of `entry` by `who`.
pub(super) async fn act(
    world: &World,
    who: &Someone,
    entry: &Identifier,
    act: VersionAct,
) -> Result<EntryDocument, Failure> {
    let around = Around::default();
    act_with((world, world.acts(), &around), who, entry, act).await
}

/// `publish` of the current draft of `entry`.
pub(super) async fn publishing(world: &World, entry: &Identifier, note: &str) -> VersionAct {
    VersionAct::Publish {
        draft: draft_of(world, entry).await,
        note: (!note.is_empty()).then(|| note.to_owned()),
    }
}

/// Publishes the current draft of `entry` as the author, with `note`.
pub(super) async fn publish(world: &World, entry: &Identifier, note: &str) -> EntryDocument {
    let publishing = publishing(world, entry, note).await;
    act(world, &author(), entry, publishing).await.unwrap()
}

/// The records of `act`, newest first.
pub(super) async fn records(world: &World, act: ActivityRecordAct) -> Vec<ActivityRecordDocument> {
    let filters = Filters {
        act: Some(act),
        ..Filters::default()
    };
    read_page(world.store, &filters, 200).await.unwrap().records
}

/// `node`, as text in canonical form.
pub(super) fn text_of(node: Option<&Node>) -> String {
    node.map_or_else(String::new, |node| {
        String::from_utf8(canonical_bytes(node)).unwrap()
    })
}
