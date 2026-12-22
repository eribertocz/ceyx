//! The verification and the restore of an archive (STO-11.10, STO-11.18), cases 5 to 9 of the
//! issue.

use ceyx_archive::Entry;

use super::super::{backup_store, restore_archive, verify_archive};
use super::memory_store::MemoryStore;
use super::{
    DRAFT, Ports, TestFolder, code_and_object, content, content_object, edits, entries_from,
    entries_of, full_store, layout_body, step_object, write_entries, write_steps,
};
use crate::check::check_store;
use crate::sequence::StepHolding;
use crate::store::CreateOutcome;

/// The signature of a local file header of a ZIP file.
const LOCAL: [u8; 4] = *b"PK\x03\x04";

/// The signature of a central directory header of a ZIP file.
const CENTRAL: [u8; 4] = *b"PK\x01\x02";

/// The offsets of every header of `signature` in `bytes`.
fn headers(bytes: &[u8], signature: [u8; 4]) -> Vec<usize> {
    bytes
        .windows(4)
        .enumerate()
        .filter(|(_, window)| *window == signature)
        .map(|(at, _)| at)
        .collect()
}

/// The archive of the store of case 35 at `path`, and the store.
async fn backed_up(folder: &TestFolder) -> (MemoryStore, std::path::PathBuf) {
    let (store, _) = full_store().await;
    let path = folder.path("store.zip");
    backup_store(&store, &path).await.unwrap();
    (store, path)
}

/// The code and object of the verification of `path`, which must fail.
async fn refused(path: &std::path::Path) -> (&'static str, Option<String>) {
    let failure = verify_archive(path).await.unwrap_err();
    let (code, object) = code_and_object(&failure);
    (code, object.map(str::to_owned))
}

#[tokio::test]
async fn sto_11_18_an_archive_with_a_compressed_entry_is_invalid() {
    let folder = TestFolder::new("compressed");
    let (_, path) = backed_up(&folder).await;
    let mut bytes = std::fs::read(&path).unwrap();
    let (local, central) = (headers(&bytes, LOCAL)[1], headers(&bytes, CENTRAL)[1]);
    bytes[local + 8] = 8;
    bytes[central + 10] = 8;
    std::fs::write(&path, bytes).unwrap();
    let name = entries_of_names(&folder).await[1].clone();
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(name))
    );
}

/// The names of the archive of the store of case 35, written again beside the test's.
async fn entries_of_names(folder: &TestFolder) -> Vec<String> {
    let (store, _) = full_store().await;
    let path = folder.path("names.zip");
    backup_store(&store, &path).await.unwrap();
    entries_of(&path)
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

#[tokio::test]
async fn sto_11_18_an_archive_with_two_entries_of_one_name_is_invalid() {
    let folder = TestFolder::new("restore-twice");
    let path = folder.path("a.zip");
    let names = [step_object(DRAFT, 1), step_object(DRAFT, 2)];
    let (store, _) = full_store().await;
    write_entries(&path, &entries_from(&store, &names));
    let mut bytes = std::fs::read(&path).unwrap();
    let length = names[0].len();
    for at in [
        headers(&bytes, LOCAL)[1] + 30,
        headers(&bytes, CENTRAL)[1] + 46,
    ] {
        bytes[at..at + length].copy_from_slice(names[0].as_bytes());
    }
    std::fs::write(&path, bytes).unwrap();
    assert_eq!(refused(&path).await.0, "CYX_STO_ARCHIVE_INVALID");
}

#[tokio::test]
async fn sto_11_18_an_entry_of_a_feed_or_of_the_registry_is_invalid() {
    let folder = TestFolder::new("feed");
    let path = folder.path("a.zip");
    for name in [
        "feeds/01938f2a-0000-7000-8000-000000000001/000000000/000000000001",
        "registry/000000000/000000000001",
        "proof/0193-check",
        "notes",
    ] {
        let entry = Entry {
            name: name.to_owned(),
            bytes: b"{}".to_vec(),
        };
        write_entries(&path, &[entry]);
        assert_eq!(
            refused(&path).await,
            ("CYX_STO_ARCHIVE_INVALID", Some(name.to_owned()))
        );
    }
}

#[tokio::test]
async fn sto_11_18_a_step_of_5_000_001_bytes_is_invalid() {
    let folder = TestFolder::new("large");
    let path = folder.path("a.zip");
    let name = step_object(DRAFT, 1);
    let entry = Entry {
        name: name.clone(),
        bytes: vec![b' '; 5_000_001],
    };
    write_entries(&path, &[entry]);
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(name))
    );
}

#[tokio::test]
async fn sto_11_18_a_content_of_64_000_001_bytes_is_invalid() {
    let folder = TestFolder::new("large-content");
    let path = folder.path("a.zip");
    let store = MemoryStore::default();
    let large = crate::sequence::write_content(&store, vec![b' '; 64_000_001], 0)
        .await
        .unwrap();
    let name = content_object(&large);
    write_entries(&path, &entries_from(&store, std::slice::from_ref(&name)));
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(name))
    );
}

#[tokio::test]
async fn sto_11_10_an_archive_with_one_byte_changed_is_invalid() {
    let folder = TestFolder::new("byte");
    let (_, path) = backed_up(&folder).await;
    let mut bytes = std::fs::read(&path).unwrap();
    let at = bytes.windows(4).position(|w| w == b"\"at\"").unwrap();
    bytes[at + 20] ^= 0x01;
    std::fs::write(&path, bytes).unwrap();
    assert_eq!(refused(&path).await.0, "CYX_STO_ARCHIVE_INVALID");
}

#[tokio::test]
async fn sto_11_10_a_step_whose_checksum_fails_is_invalid_with_its_name() {
    let folder = TestFolder::new("checksum");
    let (store, kept) = full_store().await;
    let mut entries = entries_from(&store, &kept);
    let name = step_object(DRAFT, 2);
    let entry = entries.iter_mut().find(|entry| entry.name == name).unwrap();
    let at = entry.bytes.windows(4).position(|w| w == b"\"at\"").unwrap();
    entry.bytes[at + 20] ^= 0x01;
    let path = folder.path("a.zip");
    write_entries(&path, &entries);
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(name))
    );
}

#[tokio::test]
async fn sto_11_10_a_content_that_does_not_match_its_name_is_invalid() {
    let folder = TestFolder::new("content");
    let (store, kept) = full_store().await;
    let mut entries = entries_from(&store, &kept);
    let entry = entries
        .iter_mut()
        .find(|entry| entry.name.starts_with("content/"))
        .unwrap();
    entry.bytes.push(b'!');
    let name = entry.name.clone();
    let path = folder.path("a.zip");
    write_entries(&path, &entries);
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(name))
    );
}

#[tokio::test]
async fn sto_11_10_a_sequence_with_a_gap_is_invalid() {
    let folder = TestFolder::new("restore-gap");
    let (store, kept) = full_store().await;
    let gap = step_object(DRAFT, 2);
    let names: Vec<String> = kept.into_iter().filter(|name| *name != gap).collect();
    let path = folder.path("a.zip");
    write_entries(&path, &entries_from(&store, &names));
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(step_object(DRAFT, 3)))
    );
}

#[tokio::test]
async fn sto_11_10_a_step_naming_a_content_absent_from_the_archive_is_invalid() {
    let folder = TestFolder::new("absent");
    let (store, kept) = full_store().await;
    let names: Vec<String> = kept
        .into_iter()
        .filter(|name| !name.starts_with("content/"))
        .collect();
    let path = folder.path("a.zip");
    write_entries(&path, &entries_from(&store, &names));
    assert_eq!(
        refused(&path).await,
        ("CYX_STO_ARCHIVE_INVALID", Some(step_object(DRAFT, 1)))
    );
}

#[tokio::test]
async fn sto_11_10_an_archive_whose_layout_names_2_is_invalid() {
    let folder = TestFolder::new("layout");
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let holdings = vec![StepHolding::State(layout_body(2))];
    write_steps(&store, &ports, "layout", None, holdings).await;
    let path = folder.path("a.zip");
    write_entries(&path, &entries_from(&store, &store.names()));
    assert_eq!(refused(&path).await.0, "CYX_STO_ARCHIVE_INVALID");
}

#[tokio::test]
async fn sto_11_10_a_restore_into_a_store_with_one_object_writes_nothing() {
    let folder = TestFolder::new("not-empty");
    let (_, path) = backed_up(&folder).await;
    let archive = verify_archive(&path).await.unwrap();
    let target = MemoryStore::default();
    target.put("content/notes", b"one object".to_vec());
    let failure = restore_archive(&archive, &target).await.unwrap_err();
    assert_eq!(code_and_object(&failure), ("CYX_STO_NOT_EMPTY", None));
    assert_eq!(target.names(), vec!["content/notes".to_owned()]);
    assert_eq!(target.counts().2, 0);
}

#[tokio::test]
async fn sto_11_18_a_restore_into_an_empty_store_writes_every_object() {
    let folder = TestFolder::new("restore");
    let (_, path) = backed_up(&folder).await;
    let archive = verify_archive(&path).await.unwrap();
    let target = MemoryStore::default();
    let counts = restore_archive(&archive, &target).await.unwrap();
    assert_eq!((counts.contents, counts.steps), (2, 8));
    let names: Vec<String> = entries_of(&path).into_iter().map(|e| e.name).collect();
    assert_eq!(target.names(), names);
    let report = check_store(&target).await.unwrap();
    assert!(report.damaged_contents().is_empty() && report.dropped_steps().is_empty());
    let again = folder.path("again.zip");
    backup_store(&target, &again).await.unwrap();
    assert_eq!(
        std::fs::read(&again).unwrap(),
        std::fs::read(&path).unwrap()
    );
}

#[tokio::test]
async fn sto_11_18_a_restore_writes_the_contents_first_then_each_sequence_in_order() {
    let folder = TestFolder::new("order");
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let snapshot = content(&store, "a version").await;
    write_steps(&store, &ports, DRAFT, None, edits(2, &[(2, snapshot)])).await;
    let path = folder.path("a.zip");
    backup_store(&store, &path).await.unwrap();
    let archive = verify_archive(&path).await.unwrap();
    let target = MemoryStore::default();
    target.answer_creates(CreateOutcome::Exists);
    let failure = restore_archive(&archive, &target).await.unwrap_err();
    assert_eq!(
        code_and_object(&failure),
        ("CYX_STO_CONFLICT", Some(step_object(DRAFT, 1).as_str()))
    );
    assert_eq!(target.counts().2, 2);
}

#[tokio::test]
async fn sto_11_18_a_restore_without_the_write_gives_the_counts_and_writes_nothing() {
    let folder = TestFolder::new("dry");
    let (store, path) = backed_up(&folder).await;
    let before = store.counts();
    let counts = verify_archive(&path).await.unwrap().counts();
    assert_eq!((counts.contents, counts.steps), (2, 8));
    assert_eq!(store.counts(), before);
    assert_eq!(folder.files(), vec!["store.zip".to_owned()]);
}
