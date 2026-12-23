//! A store that does not answer at once, and writes dropped while they wait for it (STO-3.17).

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::MemoryStore;

/// Waits once.
#[derive(Default)]
struct Wait(bool);

impl Future for Wait {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if std::mem::replace(&mut self.0, true) {
            return Poll::Ready(());
        }
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

/// A store in memory that waits before it does each thing and before it answers it. It can lose
/// a create on its way: whoever asked for it hears nothing, and the object is written later, just
/// before the next create of its name.
#[derive(Default)]
pub(crate) struct SlowStore {
    /// The store.
    pub(crate) inner: MemoryStore,
    /// The name whose next create is lost on its way.
    lost: Mutex<Option<String>>,
    /// The create on its way: its name and its body.
    on_its_way: Mutex<Option<(String, Vec<u8>)>>,
}

impl SlowStore {
    /// Loses the next create of `name` on its way.
    pub(crate) fn lose_next_create_of(&self, name: &str) {
        *self.lost.lock().unwrap() = Some(name.to_owned());
    }

    /// Keeps `body` on its way when the create of `name` is the one to lose.
    fn is_lost(&self, name: &str, body: &[u8]) -> bool {
        let mut lost = self.lost.lock().unwrap();
        let is_lost = lost.as_deref() == Some(name);
        if is_lost {
            *lost = None;
            *self.on_its_way.lock().unwrap() = Some((name.to_owned(), body.to_vec()));
        }
        is_lost
    }

    /// Writes the create on its way to `name`, when there is one.
    async fn arrive(&self, name: &str) {
        let arrived = self
            .on_its_way
            .lock()
            .unwrap()
            .take_if(|(on_its_way, _)| on_its_way == name);
        if let Some((name, body)) = arrived {
            let name = ObjectName::new(&name).unwrap();
            self.inner.create(&name, body).await.unwrap();
        }
    }
}

impl ObjectStore for SlowStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            if self.is_lost(name.as_str(), &body) {
                std::future::pending::<()>().await;
            }
            Wait::default().await;
            self.arrive(name.as_str()).await;
            let outcome = self.inner.create(name, body).await;
            Wait::default().await;
            outcome
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            Wait::default().await;
            self.inner.read(name, maximum_bytes).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            Wait::default().await;
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

/// Polls `future` at most `polls` times, then drops it: whether it ended before.
pub(crate) fn dropped_after<F: Future>(polls: usize, future: F) -> bool {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    (0..polls).any(|_| future.as_mut().poll(&mut context).is_ready())
}
