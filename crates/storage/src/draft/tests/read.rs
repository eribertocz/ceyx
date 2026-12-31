//! Reading a draft again and keeping it current (STO-6.2, STO-6.5, STO-3.7).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, Node, canonical_bytes, read_document,
};
use ceyx_crypto::sha256;
use ceyx_text::normalization::is_nfc;

use super::{Extra, NoteAsName, Ports, limits, new_draft, read, save, save_many, step, stored};
use crate::draft::documents::{read_version, version_bytes};
use crate::draft::{Draft, read_draft, read_draft_after, refresh};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{ContentName, StepNumber, write_content};
use crate::store::ObjectStore;

#[tokio::test]
async fn sto_6_2_a_draft_of_120_edits_read_by_another_server_gives_the_same_bytes() {
    let store = FakeStore::default();
    let draft = new_draft(&store).await;
    let held = save_many(
        &store,
        &Ports::new(1),
        &draft,
        read(&store, &draft).await,
        120,
    )
    .await;
    let again = read(&store, &draft).await;
    assert_eq!(
        version_bytes(again.version()),
        version_bytes(held.version())
    );
    assert_eq!(again.version().name, "edit 120");
    assert_eq!(again.last().map(|last| last.number().get()), Some(120));
    let other_server = save_many(&store, &Ports::new(2), &draft, again, 1).await;
    assert_eq!(
        other_server.last().map(|last| last.number().get()),
        Some(121)
    );
    assert_eq!(read(&store, &draft).await, other_server);
}

#[tokio::test]
async fn sto_6_2_a_draft_with_no_step_is_its_first_version() {
    let store = FakeStore::default();
    let draft = new_draft(&store).await;
    let held = read(&store, &draft).await;
    assert!(held.last().is_none());
    let first = read_version(&store, &draft.first_version).await.unwrap();
    assert_eq!(held.version(), &first);
    assert_eq!(held.version().name, "Sales 2026");
}

#[tokio::test]
async fn sto_6_5_a_draft_held_on_a_and_edited_on_b_is_refreshed_from_the_new_steps() {
    let store = FakeStore::default();
    let draft = new_draft(&store).await;
    let on_a = save_many(
        &store,
        &Ports::new(1),
        &draft,
        read(&store, &draft).await,
        3,
    )
    .await;
    let on_b = save_many(
        &store,
        &Ports::new(2),
        &draft,
        read(&store, &draft).await,
        2,
    )
    .await;
    let refreshed = refresh(&store, &draft, &on_a, &NoteAsName).await.unwrap();
    assert_eq!(refreshed, on_b);
    store.take_reads();
    let again = refresh(&store, &draft, &refreshed, &NoteAsName)
        .await
        .unwrap();
    assert_eq!(again, refreshed);
    assert_eq!(store.take_reads().len(), 1);
}

/// The properties of an object of a document.
type Properties = Vec<(String, Node)>;

/// `bytes`, a step, with its body changed by `change` and its checksum computed again.
fn altered_step(bytes: &[u8], change: impl Fn(&mut Vec<(String, Node)>)) -> Vec<u8> {
    let read = read_document(
        bytes,
        ContractName::Step,
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits(5_000_000, 32),
        &is_nfc,
    )
    .unwrap();
    let Node::Object(mut properties) = read.tree().clone() else {
        panic!("not an object");
    };
    for (name, node) in &mut properties {
        if let ("body", Node::Object(body)) = (name.as_str(), node) {
            change(body);
        }
    }
    properties.retain(|(name, _)| name != "checksum");
    let checksum =
        DocumentIdentity::of(&canonical_bytes(&Node::Object(properties.clone())), &sha256);
    properties.push((
        "checksum".to_owned(),
        Node::Text(checksum.as_str().to_owned()),
    ));
    canonical_bytes(&Node::Object(properties))
}

/// Replaces step 2 of `draft` with its body changed by `change`.
async fn alter_step_2(store: &FakeStore, draft: &Draft, change: impl Fn(&mut Vec<(String, Node)>)) {
    let name = draft
        .sequence
        .step_object(StepNumber::new(2).unwrap())
        .unwrap();
    let crate::store::ReadOutcome::Found(bytes) = store.read(&name, 5_000_000).await.unwrap()
    else {
        panic!("absent");
    };
    store.put(name.as_str(), altered_step(&bytes, change));
}

#[tokio::test]
async fn sto_6_2_a_step_body_that_is_not_a_stored_edit_is_corrupt() {
    let without_stored = |body: &mut Vec<(String, Node)>| body.retain(|(name, _)| name != "stored");
    let without_operations = |body: &mut Vec<(String, Node)>| {
        for (name, node) in body.iter_mut() {
            if name == "operations" {
                *node = Node::List(Vec::new());
            }
        }
    };
    let changes: [&dyn Fn(&mut Properties); 2] = [&without_stored, &without_operations];
    for change in changes {
        let store = FakeStore::default();
        let draft = new_draft(&store).await;
        save_many(
            &store,
            &Ports::new(1),
            &draft,
            read(&store, &draft).await,
            3,
        )
        .await;
        alter_step_2(&store, &draft, change).await;
        let failure = read_draft(&store, &draft, &NoteAsName).await.unwrap_err();
        assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
    }
}

#[tokio::test]
async fn sto_6_2_a_snapshot_content_deleted_is_corrupt() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    let held = save_many(&store, &ports, &draft, read(&store, &draft).await, 2).await;
    save(
        &store,
        &ports,
        &draft,
        held,
        "edit 3",
        &Extra::default(),
        true,
    )
    .await;
    let snapshot = stored(&store, &draft, 3)
        .await
        .stored
        .unwrap()
        .snapshot
        .unwrap();
    let version = read(&store, &draft).await;
    assert_eq!(version.version().name, "edit 3");
    let content = ContentName::new(digest_of(snapshot.identity.as_str()), 0).unwrap();
    store.delete(&content.object_name().unwrap()).await.unwrap();
    let failure = read_draft(&store, &draft, &NoteAsName).await.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
    assert!(step(&store, &draft, 3).await.document().body.is_some());
}

/// The SHA-256 an identity `sha256:<hex>` names.
fn digest_of(identity: &str) -> [u8; 32] {
    let hex = identity.strip_prefix("sha256:").unwrap();
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap();
    }
    digest
}

/// The draft `draft` restored to a version named `Restored`, after its step `after`, read again.
async fn restored(store: &FakeStore, draft: &Draft, after: Option<u64>) -> (Draft, String) {
    let mut version = read_version(store, &draft.first_version).await.unwrap();
    version.name = "Restored".to_owned();
    let content = write_content(store, version_bytes(&version), 0).await;
    let restored = Draft {
        sequence: draft.sequence.clone(),
        first_version: content.unwrap(),
    };
    let after = after.map(|after| StepNumber::new(after).unwrap());
    let held = read_draft_after(store, &restored, after, &NoteAsName).await;
    let name = held.map(|held| held.version().name.clone());
    (
        restored,
        name.unwrap_or_else(|failure| failure.code_text().to_owned()),
    )
}

#[tokio::test]
async fn con_48_6_sto_6_2_a_restored_draft_applies_only_the_steps_after_the_restore() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    assert_eq!(restored(&store, &draft, None).await.1, "Restored");
    let held = save_many(&store, &ports, &draft, read(&store, &draft).await, 3).await;
    let (again, name) = restored(&store, &draft, Some(3)).await;
    assert_eq!(name, "Restored", "the three steps stay as history");
    save_many(&store, &ports, &draft, held, 2).await;
    let three = StepNumber::new(3);
    let read = read_draft_after(&store, &again, three, &NoteAdded).await;
    let read = read.unwrap();
    assert_eq!(read.version().name, "Restored, edit 4, edit 5");
    assert_eq!(read.last().map(|last| last.number().get()), Some(5));
    assert_eq!(restored(&store, &draft, Some(9)).await.1, "CYX_STO_CORRUPT");
}

/// Applying an edit adds its note to the name of the version.
struct NoteAdded;

impl crate::draft::ApplyEdit for NoteAdded {
    fn apply(
        &self,
        version: &ceyx_contracts::generated::DashboardDocument,
        edit: &ceyx_contracts::generated::EditDocument,
    ) -> Result<ceyx_contracts::generated::DashboardDocument, ceyx_contracts::error::Failure> {
        let mut version = version.clone();
        let note = edit.note.clone().unwrap_or_default();
        version.name = format!("{}, {note}", version.name);
        Ok(version)
    }
}
