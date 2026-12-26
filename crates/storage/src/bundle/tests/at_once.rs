//! The files of the application stored several at once at the start of a server (CON-59.3,
//! PRF-8.4), over a store that answers out of order.

use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_contracts::error::{ErrorCode, Failure};

use super::super::sequence::FILES_AT_ONCE;
use super::{NoneCondemned, Ports, version};
use crate::bundle::body::files_bytes;
use crate::bundle::{StoredFile, read_files, store_application};
use crate::removal::save_content;
use crate::sequence::tests::fake_store::FakeStore;
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// How many files the application of these tests has: more than are written at once.
const FILES: usize = 3 * FILES_AT_ONCE + 1;

/// A store whose writes take time, the later ones less, so that they answer out of order.
#[derive(Default)]
struct UnevenStore {
    /// The store that holds the objects.
    store: FakeStore,
    /// The writes started.
    started: AtomicUsize,
    /// The writes in flight.
    in_flight: AtomicUsize,
    /// The most writes that were in flight at once.
    most: AtomicUsize,
    /// The bodies whose write fails, each with its error.
    failing: Vec<(Vec<u8>, ErrorCode)>,
}

impl ObjectStore for UnevenStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let started = self.started.fetch_add(1, Ordering::SeqCst);
            let in_flight = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(in_flight, Ordering::SeqCst);
            for _ in 0..FILES_AT_ONCE - started % FILES_AT_ONCE {
                tokio::task::yield_now().await;
            }
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            match self.failing.iter().find(|(failing, _)| *failing == body) {
                Some((_, code)) => Err(Failure::new(*code)),
                None => self.store.create(name, body).await,
            }
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        self.store.read(name, maximum_bytes)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.store.delete(name)
    }
}

/// The body of the invented file `index`.
fn body(index: usize) -> Vec<u8> {
    format!("the file {index}").into_bytes()
}

/// The invented files of an application, more than are written at once.
fn files() -> Vec<(String, Vec<u8>)> {
    (0..FILES)
        .map(|index| (format!("assets/{index:03}.js"), body(index)))
        .collect()
}

#[tokio::test]
async fn con_59_3_eng_4_1_what_is_written_several_at_once_is_what_was_written_one_by_one() {
    let one_by_one = FakeStore::default();
    let mut expected = Vec::new();
    for (path, bytes) in files() {
        let content = save_content(&one_by_one, bytes, &NoneCondemned)
            .await
            .unwrap();
        expected.push(StoredFile { path, content });
    }
    let store = UnevenStore::default();
    let ports = Ports::new();
    let held = store_application(
        &ports.writer(&store),
        &NoneCondemned,
        version("0.4.0"),
        &files(),
    )
    .await
    .unwrap();
    let stored = &held.versions()[0];
    let read = read_files(&store, &stored.version, &stored.files).await;
    assert_eq!(read.unwrap(), expected);
    // Every file is stored before the list that names it, and the list before the step.
    let sent = store.store.take_sent();
    let mut contents: Vec<Vec<u8>> = sent[..FILES].to_vec();
    contents.sort();
    let mut bodies: Vec<Vec<u8>> = (0..FILES).map(body).collect();
    assert_ne!(
        sent[..FILES],
        bodies,
        "the store answered in the order of the list"
    );
    bodies.sort();
    assert_eq!(contents, bodies);
    assert_eq!(
        sent[FILES],
        files_bytes(version("0.4.0"), &expected).unwrap()
    );
    assert_eq!(sent.len(), FILES + 2);
}

#[tokio::test]
async fn con_59_3_prf_8_4_the_files_are_written_several_at_once_and_never_more_than_the_bound() {
    let store = UnevenStore::default();
    let ports = Ports::new();
    store_application(
        &ports.writer(&store),
        &NoneCondemned,
        version("0.4.0"),
        &files(),
    )
    .await
    .unwrap();
    assert_eq!(store.most.load(Ordering::SeqCst), FILES_AT_ONCE);
}

#[tokio::test]
async fn con_59_3_a_file_that_is_not_stored_fails_the_start_and_no_step_of_bundles_is_written() {
    // The second fails sooner than the first: the first of the list is the one that answers.
    let store = UnevenStore {
        failing: vec![
            (body(2), ErrorCode::STO_CONFLICT),
            (body(9), ErrorCode::STO_CORRUPT),
        ],
        ..UnevenStore::default()
    };
    let ports = Ports::new();
    let failure = store_application(
        &ports.writer(&store),
        &NoneCondemned,
        version("0.4.0"),
        &files(),
    )
    .await
    .unwrap_err();
    assert_eq!(failure, Failure::new(ErrorCode::STO_CONFLICT));
    let bodies: Vec<Vec<u8>> = (0..FILES).map(body).collect();
    let sent = store.store.take_sent();
    assert!(sent.iter().all(|written| bodies.contains(written)));
}
