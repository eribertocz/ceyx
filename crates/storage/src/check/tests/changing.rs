//! The check of a store that servers write and clean while it runs (STO-11.1, STO-11.13).

use std::sync::Mutex;

use super::memory_store::MemoryStore;
use super::{Ports, checked, content, content_object, listed, new_store, step_object, write_draft};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// The sequence of the snapshots, whose first steps cleaning removes (STO-9.10).
const SNAPSHOTS: &str = "work/snapshots";

/// A chain of the activity log, which cleaning removes whole (STO-9.10).
const CHAIN: &str = "activity/2026-06-30/01938f2a-0000-7000-8000-000000000001";

/// A draft, whose steps cleaning keeps (STO-9.10).
const DRAFT: &str = "drafts/d_7k2m";

/// What others do to a store.
#[derive(Default)]
struct Changes {
    /// The objects written, with their bytes.
    written: Vec<(String, Vec<u8>)>,
    /// The objects deleted.
    deleted: Vec<String>,
}

/// A store whose whole list takes time: others change it once `content/` is listed, and again
/// once the rest is.
struct ChangingStore {
    /// The store.
    inner: MemoryStore,
    /// What happens between `content/` and the rest.
    during: Mutex<Changes>,
    /// What happens after the list.
    after: Mutex<Changes>,
}

impl ChangingStore {
    /// `inner`, with what happens `during` its list and `after` it.
    fn new(inner: MemoryStore, during: Changes, after: Changes) -> Self {
        Self {
            inner,
            during: Mutex::new(during),
            after: Mutex::new(after),
        }
    }

    /// Does `changes`, once.
    fn change(&self, changes: &Mutex<Changes>) {
        let changes = std::mem::take(&mut *changes.lock().unwrap());
        for (name, bytes) in changes.written {
            self.inner.put(&name, bytes);
        }
        for name in changes.deleted {
            self.inner.remove(&name);
        }
    }
}

impl ObjectStore for ChangingStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.inner.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.inner.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            if !prefix.is_empty() {
                return self.inner.list(prefix).await;
            }
            let mut names = self.inner.list("content/").await?;
            self.change(&self.during);
            let rest = self.inner.list("").await?;
            names.extend(
                rest.into_iter()
                    .filter(|name| !name.as_str().starts_with("content/")),
            );
            self.change(&self.after);
            Ok(names)
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

/// A store of two snapshots, the second written, content first, while the store is listed; and
/// the name of the content of the second.
async fn written_while_listed() -> (ChangingStore, String) {
    let store = new_store();
    let first = content(&store, "snapshot 1").await;
    let second = content(&store, "snapshot 2").await;
    let steps = [(1, first), (2, second)];
    write_draft(&store, &Ports::new(1), SNAPSHOTS, 2, &steps).await;
    let named = content_object(&second);
    let mut during = Changes::default();
    for name in [named.clone(), step_object(SNAPSHOTS, 2)] {
        during.written.push((name.clone(), store.bytes(&name)));
        store.remove(&name);
    }
    (ChangingStore::new(store, during, Changes::default()), named)
}

#[tokio::test]
async fn sto_11_13_a_step_and_its_content_written_while_the_store_is_listed_are_whole() {
    let (store, _) = written_while_listed().await;
    assert!(checked(&store).await.is_clean());
    assert!(checked(&store).await.is_clean());
}

#[tokio::test]
async fn sto_11_13_a_content_not_listed_that_is_absent_or_damaged_makes_its_step_unusable() {
    let (store, named) = written_while_listed().await;
    store.during.lock().unwrap().written.remove(0);
    let (damaged, dropped) = listed(&checked(&store).await);
    assert!(damaged.is_empty());
    assert_eq!(dropped, [step_object(SNAPSHOTS, 2)]);

    let (store, _) = written_while_listed().await;
    store.during.lock().unwrap().written[0].1[0] ^= 0x01;
    let (damaged, dropped) = listed(&checked(&store).await);
    assert_eq!(damaged, [named]);
    assert_eq!(dropped, [step_object(SNAPSHOTS, 2)]);
}

/// What the check lists as dropped when the steps `gone` of the 5 steps of `sequence`, and then
/// the contents they name, are deleted once the store is listed.
async fn dropped_after_deleting(sequence: &str, gone: &[u64]) -> Vec<String> {
    let store = new_store();
    let mut steps = Vec::new();
    for number in 1..=5 {
        steps.push((number, content(&store, &format!("content {number}")).await));
    }
    write_draft(&store, &Ports::new(1), sequence, 5, &steps).await;
    let named = steps
        .iter()
        .filter(|(number, _)| gone.contains(number))
        .map(|(_, name)| content_object(name));
    let after = Changes {
        written: Vec::new(),
        deleted: gone
            .iter()
            .map(|number| step_object(sequence, *number))
            .chain(named)
            .collect(),
    };
    let store = ChangingStore::new(store, Changes::default(), after);
    let (damaged, dropped) = listed(&checked(&store).await);
    assert!(damaged.is_empty(), "{damaged:?}");
    dropped
}

#[tokio::test]
async fn sto_9_10_sto_11_13_what_a_cleaning_removes_after_the_list_is_not_damage() {
    let none: [String; 0] = [];
    assert_eq!(dropped_after_deleting(SNAPSHOTS, &[1, 2]).await, none);
    assert_eq!(dropped_after_deleting("bundles", &[3]).await, none);
    assert_eq!(dropped_after_deleting(CHAIN, &[1, 2, 3]).await, none);
    assert_eq!(dropped_after_deleting(CHAIN, &[1, 2, 3, 4, 5]).await, none);
}

#[tokio::test]
async fn sto_9_10_sto_11_13_a_step_gone_after_the_list_that_no_cleaning_removes_is_a_gap() {
    let steps = |sequence, numbers: std::ops::RangeInclusive<u64>| -> Vec<String> {
        numbers
            .map(|number| step_object(sequence, number))
            .collect()
    };
    assert_eq!(
        dropped_after_deleting(DRAFT, &[1]).await,
        steps(DRAFT, 2..=5)
    );
    assert_eq!(
        dropped_after_deleting(DRAFT, &[3]).await,
        steps(DRAFT, 4..=5)
    );
    for sequence in [SNAPSHOTS, CHAIN] {
        let dropped = dropped_after_deleting(sequence, &[1, 4]).await;
        assert_eq!(dropped, steps(sequence, 5..=5));
    }
}
