//! The backup of a store (STO-11.4, STO-11.9, STO-11.16, STO-11.17), cases 1 to 4 of the issue.

use std::fmt::Write as _;

use super::super::{archive_in, backup_store, verify_archive, verify_backup};
use super::memory_store::MemoryStore;
use super::{
    CHAIN, DRAFT, PLAIN_DRAFT, Ports, TestFolder, code_and_object, content, content_object, edits,
    entries_of, full_store, step_object, write_steps,
};

/// The signature of a local file header of a ZIP file.
const LOCAL: [u8; 4] = *b"PK\x03\x04";

/// The little-endian 16-bit field of `bytes` at `at`.
fn field(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[tokio::test]
async fn sto_11_16_two_backups_of_one_store_give_the_same_bytes_in_name_order() {
    let (store, kept) = full_store().await;
    let folder = TestFolder::new("twice");
    let (first, second) = (folder.path("first.zip"), folder.path("second.zip"));
    let counts = backup_store(&store, &first).await.unwrap();
    backup_store(&store, &second).await.unwrap();
    let bytes = std::fs::read(&first).unwrap();
    assert_eq!(bytes, std::fs::read(&second).unwrap());
    let names: Vec<String> = entries_of(&first).into_iter().map(|e| e.name).collect();
    assert_eq!(names, kept);
    assert_eq!((counts.contents, counts.steps), (2, 8));
    assert!(names.iter().all(|name| !name.starts_with("feeds/")
        && !name.starts_with("registry/")
        && !name.starts_with("proof/")));
    let locals: Vec<usize> = bytes
        .windows(4)
        .enumerate()
        .filter(|(_, window)| *window == LOCAL)
        .map(|(at, _)| at)
        .collect();
    assert_eq!(locals.len(), kept.len());
    for at in locals {
        assert_eq!(field(&bytes, at + 8), 0, "stored");
        assert_eq!((field(&bytes, at + 10), field(&bytes, at + 12)), (0, 0x21));
    }
}

#[tokio::test]
async fn sto_11_4_a_backup_writes_nothing_to_the_store_and_registers_no_feed() {
    let (store, _) = full_store().await;
    let before = store.names();
    let (_, _, creates) = store.counts();
    let folder = TestFolder::new("no-write");
    backup_store(&store, &folder.path("a.zip")).await.unwrap();
    assert_eq!(store.names(), before);
    assert_eq!(store.counts().2, creates);
}

#[tokio::test]
async fn sto_11_17_a_backup_to_an_existing_file_is_refused_and_reads_nothing() {
    let (store, _) = full_store().await;
    let folder = TestFolder::new("exists");
    let path = folder.path("a.zip");
    std::fs::write(&path, b"an earlier file").unwrap();
    let counts = store.counts();
    let failure = backup_store(&store, &path).await.unwrap_err();
    assert_eq!(code_and_object(&failure), ("CYX_STO_ARCHIVE_EXISTS", None));
    assert_eq!(std::fs::read(&path).unwrap(), b"an earlier file");
    assert_eq!(store.counts(), counts);
    assert_eq!(folder.files(), vec!["a.zip".to_owned()]);
}

#[tokio::test]
async fn sto_11_17_a_backup_whose_store_fails_during_the_copy_leaves_no_file() {
    let (store, _) = full_store().await;
    let folder = TestFolder::new("fails");
    store.fail_read(4);
    let failure = backup_store(&store, &folder.path("a.zip"))
        .await
        .unwrap_err();
    assert_eq!(failure.failure.code_text(), "CYX_STO_UNAVAILABLE");
    assert!(folder.files().is_empty());
}

#[tokio::test]
async fn sto_11_9_a_step_absent_on_the_way_fails_the_backup_with_its_name() {
    let (store, _) = full_store().await;
    let folder = TestFolder::new("gap");
    let second = step_object(DRAFT, 2);
    store.remove(&second);
    let failure = backup_store(&store, &folder.path("a.zip"))
        .await
        .unwrap_err();
    assert_eq!(
        code_and_object(&failure),
        ("CYX_STO_CORRUPT", Some(second.as_str()))
    );
    assert!(folder.files().is_empty());
}

#[tokio::test]
async fn sto_11_9_a_damaged_named_content_fails_the_backup_with_its_name() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let snapshot = content(&store, "a version").await;
    write_steps(&store, &ports, DRAFT, None, edits(1, &[(1, snapshot)])).await;
    let object = content_object(&snapshot);
    store.put(&object, b"another version".to_vec());
    let folder = TestFolder::new("damaged");
    let failure = backup_store(&store, &folder.path("a.zip"))
        .await
        .unwrap_err();
    assert_eq!(
        code_and_object(&failure),
        ("CYX_STO_CORRUPT", Some(object.as_str()))
    );
    assert!(folder.files().is_empty());
}

#[tokio::test]
async fn sto_11_9_a_backup_while_a_writer_adds_steps_is_a_consistent_cut() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let first = content(&store, "first version").await;
    let last = write_steps(&store, &ports, DRAFT, None, edits(3, &[(1, first)])).await;
    write_steps(&store, &ports, PLAIN_DRAFT, None, edits(1, &[])).await;
    let later = content(&store, "a later version").await;
    write_steps(&store, &ports, DRAFT, last, edits(2, &[(2, later)])).await;
    let mut arriving = Vec::new();
    for name in [
        content_object(&later),
        step_object(DRAFT, 4),
        step_object(DRAFT, 5),
    ] {
        arriving.push((name.clone(), store.remove(&name)));
    }
    write_steps(&store, &ports, CHAIN, None, edits(1, &[])).await;
    store.arrive_at_read(2, arriving);
    let folder = TestFolder::new("writer");
    let path = folder.path("a.zip");
    backup_store(&store, &path).await.unwrap();
    let names: Vec<String> = entries_of(&path).into_iter().map(|e| e.name).collect();
    let mut expected = vec![
        content_object(&first),
        step_object(CHAIN, 1),
        step_object(DRAFT, 1),
        step_object(DRAFT, 2),
        step_object(DRAFT, 3),
        step_object(PLAIN_DRAFT, 1),
    ];
    expected.sort();
    assert_eq!(names, expected);
    assert!(store.names().contains(&step_object(DRAFT, 5)));
    assert_eq!(verify_archive(&path).await.unwrap().counts().steps, 5);
}

/// The SHA-256 of the archive of [`full_store`], on every platform and in every version.
const FULL_ARCHIVE: &str = "c50f390eee04da62ee7bac6c91cec50ff0229fa35f76fc2c7bfdb58a6499af29";

#[tokio::test]
async fn rel_4_3_test_case_16a_one_store_gives_the_archive_every_platform_and_version_gives() {
    let (store, _) = full_store().await;
    let folder = TestFolder::new("pinned");
    std::fs::create_dir_all(folder.path("backup")).unwrap();
    let archive = archive_in(&folder.path("backup"));
    assert_eq!(archive, folder.path("backup").join("ceyx-backup.zip"));
    let counts = backup_store(&store, &archive).await.unwrap();
    let digest = ceyx_crypto::sha256(&std::fs::read(&archive).unwrap());
    let digits = digest.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    });
    assert_eq!(digits, FULL_ARCHIVE, "older backups would no longer verify");
    assert_eq!(verify_backup(&archive).await.unwrap(), counts);
}

#[tokio::test]
async fn rel_4_4_a_byte_a_restore_reads_nowhere_makes_the_backup_invalid() {
    let (store, _) = full_store().await;
    let folder = TestFolder::new("changed");
    let archive = folder.path("a.zip");
    backup_store(&store, &archive).await.unwrap();
    let mut bytes = std::fs::read(&archive).unwrap();
    // The time of the first local header: the central directory holds the one that is read.
    bytes[10] ^= 1;
    std::fs::write(&archive, bytes).unwrap();
    assert!(verify_archive(&archive).await.is_ok());
    let failure = verify_backup(&archive).await.unwrap_err();
    assert_eq!(code_and_object(&failure), ("CYX_STO_ARCHIVE_INVALID", None));
}
