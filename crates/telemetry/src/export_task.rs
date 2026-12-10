//! The task of one signal: a batch every 5 s, at once when 512 items wait, one call at a time,
//! and one last call at stop (ADM-6.12).

use std::future::Future;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Period, every};

use crate::queue::{BATCH, Queue};

/// Sends one batch of items of a signal.
pub(crate) trait BatchExporter<Item>: Send + Sync + 'static {
    /// Sends `items` in one call; `true` when the destination took them (a `2xx` answer).
    fn export(&self, items: Vec<Item>) -> impl Future<Output = bool> + Send;
}

/// What woke the task.
enum Wake {
    /// The export stops.
    Stop,
    /// A tick of the period.
    Tick,
    /// A batch may wait.
    BatchReady,
}

/// Runs the task of the signal of `queue` until the export stops, ticking every `period` on
/// `clock`.
pub(crate) async fn run<Item, Exporter>(
    clock: Arc<dyn Clock>,
    period: Period,
    queue: Arc<Queue<Item>>,
    exporter: Exporter,
) where
    Item: Send,
    Exporter: BatchExporter<Item>,
{
    let mut interval = every(&*clock, period);
    loop {
        let wake = tokio::select! {
            biased;
            () = queue.stopping() => Wake::Stop,
            () = interval.tick() => Wake::Tick,
            () = queue.batch_ready() => Wake::BatchReady,
        };
        match wake {
            Wake::Stop => {
                send(&queue, &exporter, queue.take_all()).await;
                return;
            }
            Wake::Tick => send(&queue, &exporter, queue.take_batch()).await,
            Wake::BatchReady => {}
        }
        // Once the export stops, what waits leaves in the one last call of the next turn.
        while !queue.is_closed() && queue.waiting() >= BATCH {
            send(&queue, &exporter, queue.take_batch()).await;
        }
    }
}

/// Sends `items` in one call, when there are any; counts them as dropped when the call fails.
async fn send<Item, Exporter>(queue: &Queue<Item>, exporter: &Exporter, items: Vec<Item>)
where
    Exporter: BatchExporter<Item>,
{
    let count = u64::try_from(items.len()).unwrap_or(u64::MAX);
    if count > 0 && !exporter.export(items).await {
        queue.count_dropped(count);
    }
}
