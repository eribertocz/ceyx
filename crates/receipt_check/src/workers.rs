//! The bounded workers on which fingerprints are computed (RCT-2.6, PRF-3.3).

use std::num::NonZeroUsize;
use std::sync::Arc;

use tokio::sync::Semaphore;
use tokio::task::{JoinSet, spawn_blocking};

/// A bounded pool of threads that may block, never those that serve requests. Work waits for a free
/// one. Interactive work and exports have one each, of the same size (PRF-3.3), so that neither
/// waits for the other; a clone is the same pool.
#[derive(Clone, Debug)]
pub struct FingerprintWorkers {
    /// How many work at once.
    size: NonZeroUsize,
    /// The places of those that work.
    places: Arc<Semaphore>,
}

impl FingerprintWorkers {
    /// A pool of `size` workers.
    #[must_use]
    pub fn new(size: NonZeroUsize) -> Self {
        Self {
            size,
            places: Arc::new(Semaphore::new(size.get())),
        }
    }

    /// A pool of half the cores of this machine, and of one worker at least (RCT-2.6).
    #[must_use]
    pub fn half_of_the_cores() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
        Self::new(NonZeroUsize::new(cores / 2).unwrap_or(NonZeroUsize::MIN))
    }

    /// How many work at once.
    #[must_use]
    pub const fn size(&self) -> NonZeroUsize {
        self.size
    }

    /// What `work` gives, done by a worker once one is free; `None` when it did not end.
    pub(crate) async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        let place = Arc::clone(&self.places).acquire_owned().await.ok()?;
        spawn_blocking(move || {
            let done = work();
            // The place is given back when the work ends, also when nobody waits for it any more.
            drop(place);
            done
        })
        .await
        .ok()
    }

    /// Does every one of `works`, as many at once as there are workers, and gives `each` what each
    /// one gave, in no order. Never more of them wait than work, so that one large result does not
    /// keep the others out.
    pub(crate) async fn run_every<T: Send + 'static, Work>(
        &self,
        works: impl IntoIterator<Item = Work>,
        mut each: impl FnMut(Option<T>),
    ) where
        Work: FnOnce() -> T + Send + 'static,
    {
        let mut working = JoinSet::new();
        for work in works {
            if working.len() >= self.size.get()
                && let Some(done) = working.join_next().await
            {
                each(done.ok().flatten());
            }
            let workers = self.clone();
            working.spawn(async move { workers.run(work).await });
        }
        while let Some(done) = working.join_next().await {
            each(done.ok().flatten());
        }
    }
}
