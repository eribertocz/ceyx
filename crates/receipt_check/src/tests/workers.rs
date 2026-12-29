//! The bounded workers (RCT-2.6, PRF-3.3).

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::FingerprintWorkers;

fn pool(size: usize) -> FingerprintWorkers {
    FingerprintWorkers::new(NonZeroUsize::new(size).unwrap())
}

/// Counts how many work at once, and the threads that work.
#[derive(Default)]
struct Seen {
    now: AtomicUsize,
    most: AtomicUsize,
    threads: Mutex<HashSet<thread::ThreadId>>,
}

impl Seen {
    fn work(&self) {
        let now = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.most.fetch_max(now, Ordering::SeqCst);
        self.threads.lock().unwrap().insert(thread::current().id());
        thread::sleep(Duration::from_millis(2));
        self.now.fetch_sub(1, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn rct_2_6_prf_3_3_no_more_work_at_once_than_workers_and_never_on_the_thread_of_requests() {
    for size in [1, 3] {
        let workers = pool(size);
        let seen = Arc::new(Seen::default());
        let mut done = 0;
        let works = |count: usize| {
            (0..count).map(|_| {
                let seen = Arc::clone(&seen);
                move || seen.work()
            })
        };
        // Two results in course share one pool.
        let other = workers.clone();
        let ((), ()) = tokio::join!(
            workers.run_every(works(20), |end| done += usize::from(end.is_some())),
            other.run_every(works(20), |end| assert!(end.is_some())),
        );
        assert_eq!(done, 20);
        assert_eq!(seen.most.load(Ordering::SeqCst), size);
        assert!(
            !seen
                .threads
                .lock()
                .unwrap()
                .contains(&thread::current().id())
        );
    }
}

#[tokio::test]
async fn prf_3_3_two_pools_do_not_wait_for_each_other() {
    let (interactive, exports) = (pool(1), pool(1));
    let (free, wait) = std::sync::mpsc::channel::<()>();
    let export = tokio::spawn(async move { exports.run(move || wait.recv().is_ok()).await });
    tokio::task::yield_now().await;
    assert_eq!(interactive.run(|| 7).await, Some(7));
    free.send(()).unwrap();
    assert_eq!(export.await.unwrap(), Some(true));
}

#[test]
fn rct_2_6_a_pool_has_at_most_half_the_cores() {
    let cores = thread::available_parallelism().unwrap().get();
    let shown = format!("{:?}", FingerprintWorkers::half_of_the_cores());
    let half = (cores / 2).max(1);
    assert!(shown.contains(&format!("size: {half},")), "{shown}");
}

#[tokio::test]
async fn rct_2_6_a_worker_that_fails_gives_nothing_and_leaves_its_place() {
    let workers = pool(1);
    let failed: Option<()> = workers.run(|| panic!("a defect of the test")).await;
    assert_eq!(failed, None);
    assert_eq!(workers.run(|| 7).await, Some(7));
}
