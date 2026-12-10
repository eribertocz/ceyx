//! The queue of one signal: at most 2 048 items wait, the rest is dropped and counted
//! (ADM-6.10).

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::sync::Notify;

use crate::lock::lock;

/// The most items that wait in the queue of a signal (ADM-6.10).
const CAPACITY: usize = 2_048;
/// The most items of one call, and the number that sends a call at once (ADM-6.12).
pub(crate) const BATCH: usize = 512;

/// What the queue holds behind its lock.
struct QueueState<Item> {
    /// The items that wait, the oldest first.
    items: VecDeque<Item>,
    /// Whether the export stopped: then every new item is dropped.
    closed: bool,
}

/// The queue of one signal, shared by the code that records and the task that sends.
pub(crate) struct Queue<Item> {
    /// The items and whether the queue is closed.
    state: Mutex<QueueState<Item>>,
    /// The items dropped since the start.
    dropped: AtomicU64,
    /// Told when a batch of [`BATCH`] items waits.
    batch_ready: Notify,
    /// Told when the export stops.
    stopping: Notify,
}

impl<Item> Queue<Item> {
    /// An empty, open queue.
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(QueueState {
                items: VecDeque::new(),
                closed: false,
            }),
            dropped: AtomicU64::new(0),
            batch_ready: Notify::new(),
            stopping: Notify::new(),
        }
    }

    /// Adds `item` after the others; drops and counts it when the queue is full or closed. Never
    /// waits.
    pub(crate) fn push(&self, item: Item) {
        let waiting = {
            let mut state = lock(&self.state);
            if state.closed || state.items.len() >= CAPACITY {
                None
            } else {
                state.items.push_back(item);
                Some(state.items.len())
            }
        };
        match waiting {
            None => self.count_dropped(1),
            Some(count) if count >= BATCH => self.batch_ready.notify_one(),
            Some(_) => {}
        }
    }

    /// Takes up to [`BATCH`] items, the oldest first.
    pub(crate) fn take_batch(&self) -> Vec<Item> {
        let mut state = lock(&self.state);
        let count = state.items.len().min(BATCH);
        state.items.drain(..count).collect()
    }

    /// Takes every item that waits.
    pub(crate) fn take_all(&self) -> Vec<Item> {
        lock(&self.state).items.drain(..).collect()
    }

    /// The number of items that wait.
    pub(crate) fn waiting(&self) -> usize {
        lock(&self.state).items.len()
    }

    /// Closes the queue: every later item is dropped, and the task is told to stop.
    pub(crate) fn close(&self) {
        lock(&self.state).closed = true;
        self.stopping.notify_one();
    }

    /// Whether the export stopped.
    pub(crate) fn is_closed(&self) -> bool {
        lock(&self.state).closed
    }

    /// Adds `count` to the items dropped.
    pub(crate) fn count_dropped(&self, count: u64) {
        self.dropped.fetch_add(count, Ordering::Relaxed);
    }

    /// The items dropped since the start.
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Ends when a batch of [`BATCH`] items may wait.
    pub(crate) async fn batch_ready(&self) {
        self.batch_ready.notified().await;
    }

    /// Ends when the export stops.
    pub(crate) async fn stopping(&self) {
        self.stopping.notified().await;
    }
}
