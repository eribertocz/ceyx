//! The download of the activity log over a slow store (CON-67.7, STO-3.17).

use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_activity_log::record::{Act, Door, Ended, RecordedAct};
use ceyx_clock_and_randomness::Clock;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use tokio::sync::Semaphore;

use super::super::days::DayRange;
use super::super::download::download_of;
use super::store::MemoryStore;
use super::{ISSUER, Server, administrator, kept, members};

/// The store of a server each read of which waits for the test to let it go.
struct Slow {
    /// The store.
    inner: &'static MemoryStore,
    /// One permit for each request that may go.
    go: Semaphore,
    /// The requests asked.
    asked: AtomicUsize,
}

impl Slow {
    /// Counts one request, which waits for its permit.
    async fn wait(&self) {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.go.acquire().await.unwrap().forget();
    }
}

impl ObjectStore for Slow {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.inner.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.wait().await;
            self.inner.read(name, most).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.wait().await;
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

/// Records `count` sign-ins on `server`.
async fn sign_ins(server: &Server, count: usize) {
    for _ in 0..count {
        let request = uuid::Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0008);
        let act = Act::of_person(RecordedAct::SignIn, ISSUER, "ana", Door::Browser, request);
        let act = act.unwrap();
        server.recorder.ended(&act, Ended::Done).await.unwrap();
    }
}

#[tokio::test]
async fn con_67_7_sto_3_17_test_case_12a_a_download_closed_reads_nothing_more() {
    let server = Server::new(administrator()).await;
    sign_ins(&server, 30).await;
    let store = kept(Slow {
        inner: server.store,
        go: Semaphore::new(1),
        asked: AtomicUsize::new(0),
    });
    let asked = || store.asked.load(Ordering::SeqCst);
    let range = DayRange::of(Some("2026-12-18"), Some("2027-01-17")).unwrap();
    assert_eq!(range.days().len(), 31);
    let (stream, work) = download_of(store, range, server.clock.wall_time())
        .unwrap()
        .into_course();
    let work = tokio::spawn(work.run());
    // The first request was let go; the next ones are in course during the first day.
    while asked() < 2 {
        tokio::task::yield_now().await;
    }
    drop(stream);
    work.await.unwrap();
    let before = asked();
    store.go.add_permits(10_000);
    for _ in 0..200 {
        tokio::task::yield_now().await;
    }
    assert_eq!(asked(), before, "no read begins after the ones in course");
}

#[tokio::test]
async fn con_67_7_a_download_goes_to_its_end_while_its_answer_is_read() {
    let server = Server::new(administrator()).await;
    sign_ins(&server, 30).await;
    let range = DayRange::of(Some("2026-12-17"), Some("2026-12-19")).unwrap();
    let (mut stream, work) = download_of(server.store, range, server.clock.wall_time())
        .unwrap()
        .into_course();
    let work = tokio::spawn(work.run());
    let mut lines = Vec::new();
    while let Some(line) = stream.next().await {
        lines.push(String::from_utf8(line).unwrap());
    }
    work.await.unwrap();
    assert_eq!(
        lines.iter().filter(|line| line.contains("sign_in")).count(),
        30
    );
    assert!(lines.iter().all(|line| line.ends_with("}\n")));
    let at = |line: &String| members(line, "at").first().cloned();
    assert!(lines.windows(2).all(|pair| at(&pair[0]) <= at(&pair[1])));
}
