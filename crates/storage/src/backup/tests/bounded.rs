//! What a backup and a restore hold in memory (STO-11.17), and the archive of 0.3.0 (STO-11.11,
//! STO-11.16).

use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_archive::Entry;

use super::super::objects::OBJECTS_AT_ONCE;
use super::super::{ArchiveCounts, backup_store, restore_archive, verify_archive, verify_backup};
use super::memory_store::MemoryStore;
use super::{Ports, TestFolder, code_and_object, content, edits, write_entries, write_steps};
use crate::check::check_store;
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// An archive the code of 0.3.0 wrote of a small invented library: entries, folders with their
/// grants, a name, the activity log and content.
const ARCHIVE_OF_0_3_0: &[u8] = include_bytes!("archive_0_3_0.zip");

/// A store that counts the objects read or written at once: each request takes a few turns.
#[derive(Default)]
struct Counted {
    /// The store.
    inner: MemoryStore,
    /// The requests in course.
    now: AtomicUsize,
    /// The most in course at once.
    most: AtomicUsize,
}

impl Counted {
    /// Takes the turns of a request in course.
    async fn course(&self) {
        let now = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.most.fetch_max(now, Ordering::SeqCst);
        for _ in 0..3 {
            tokio::task::yield_now().await;
        }
        self.now.fetch_sub(1, Ordering::SeqCst);
    }

    /// The most requests in course at once since the last call.
    fn take_most(&self) -> usize {
        self.most.swap(0, Ordering::SeqCst)
    }
}

impl ObjectStore for Counted {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.course().await;
            self.inner.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.course().await;
            self.inner.read(name, maximum).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

#[tokio::test]
async fn sto_11_17_a_backup_and_a_restore_hold_a_few_objects_of_a_store_of_any_size() {
    assert_eq!(OBJECTS_AT_ONCE, 8, "each twice at most: 16 objects");
    let (store, ports) = (Counted::default(), Ports::new(1));
    for draft in 0..60 {
        let snapshot = content(&store.inner, &format!("version of {draft}")).await;
        let draft = format!("drafts/d_{draft:02}");
        write_steps(
            &store.inner,
            &ports,
            &draft,
            None,
            edits(2, &[(1, snapshot)]),
        )
        .await;
    }
    let folder = TestFolder::new("bounded");
    let path = folder.path("a.zip");
    let counts = backup_store(&store, &path).await.unwrap();
    assert_eq!((counts.contents, counts.steps), (60, 120));
    assert_eq!(store.take_most(), OBJECTS_AT_ONCE);

    let archive = verify_archive(&path).await.unwrap();
    let target = Counted::default();
    restore_archive(&archive, &target).await.unwrap();
    assert_eq!(target.take_most(), OBJECTS_AT_ONCE);
    assert_eq!(target.inner.names(), store.inner.names());
}

#[tokio::test]
async fn sto_11_11_sto_11_16_the_archive_of_0_3_0_is_restored_and_backed_up_to_the_same_bytes() {
    let folder = TestFolder::new("archive-0-3-0");
    let path = folder.path("a.zip");
    std::fs::write(&path, ARCHIVE_OF_0_3_0).unwrap();
    let counts = ArchiveCounts {
        contents: 6,
        steps: 18,
    };
    assert_eq!(verify_backup(&path).await.unwrap(), counts);
    let archive = verify_archive(&path).await.unwrap();
    let store = MemoryStore::default();
    assert_eq!(restore_archive(&archive, &store).await.unwrap(), counts);
    let report = check_store(&store).await.unwrap();
    assert!(report.damaged_contents().is_empty() && report.dropped_steps().is_empty());
    let again = folder.path("again.zip");
    backup_store(&store, &again).await.unwrap();
    let same = std::fs::read(&again).unwrap().eq(ARCHIVE_OF_0_3_0);
    assert!(same, "the same bytes");
}

#[tokio::test]
async fn sto_11_10_an_object_that_changed_since_the_archive_was_verified_is_not_written() {
    for damaged in ["content/", "drafts/"] {
        let (store, ports) = (MemoryStore::default(), Ports::new(1));
        let snapshot = content(&store, "a version").await;
        write_steps(
            &store,
            &ports,
            "drafts/d_a",
            None,
            edits(1, &[(1, snapshot)]),
        )
        .await;
        let folder = TestFolder::new("changed-since");
        let path = folder.path("a.zip");
        backup_store(&store, &path).await.unwrap();
        let archive = verify_archive(&path).await.unwrap();

        let mut entries: Vec<Entry> = super::entries_of(&path);
        let entry = entries
            .iter_mut()
            .find(|entry| entry.name.starts_with(damaged))
            .unwrap();
        *entry.bytes.last_mut().unwrap() ^= 1;
        let name = entry.name.clone();
        write_entries(&path, &entries);
        let target = MemoryStore::default();
        let failure = restore_archive(&archive, &target).await.unwrap_err();
        assert_eq!(
            code_and_object(&failure),
            ("CYX_STO_ARCHIVE_INVALID", Some(name.as_str()))
        );
        assert!(!target.names().contains(&name));
    }
}
