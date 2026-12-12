//! The rows STO-12.8, STO-12.11 and STO-12.13 on a store in memory, with short durations and
//! the clock of the system (case 5 of #195).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{ScriptedRandomness, SystemClock};
use ceyx_contracts::generated::Uuid;
use ceyx_storage::store::ObjectStore;

use super::{MemoryStore, invented_bytes};
use crate::feed_rows::{FeedDurations, measure_feeds};
use crate::report::report;
use crate::servers::{Ports, Server};

/// The short durations of the test: 10 acts for STO-12.8, 2 seconds of STO-12.11, 10 seconds
/// idle after 3 quiet seconds.
fn short() -> FeedDurations {
    FeedDurations {
        changes: 10,
        acts_length: Duration::from_secs(2),
        quiet: Duration::from_secs(3),
        idle: Duration::from_secs(10),
    }
}

/// A server of the test on `store`, with an invented identity.
fn server(store: &Arc<MemoryStore>, number: u32) -> Server {
    Server {
        store: Arc::clone(store) as Arc<dyn ObjectStore>,
        identity: Uuid::parse(&format!("0193a000-0000-7000-8000-{number:012}")).unwrap(),
    }
}

/// Whether `line` is the verdict line of the row `id`: `pass` or `fail: …` (criterion 8).
fn is_verdict(line: &str, id: &str) -> bool {
    line == format!("{id} pass") || line.starts_with(&format!("{id} fail: "))
}

/// Runs the three rows and checks their order and the form of their lines, not their verdicts:
/// the latencies of this run are those of a shared machine, not of a store (row 5 of #195).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sto_12_8_sto_12_11_sto_12_13_the_three_rows_run_in_order_on_a_store_in_memory() {
    let store = Arc::new(MemoryStore::default());
    let servers = [server(&store, 1), server(&store, 2), server(&store, 3)];
    let ports = Ports {
        clock: Arc::new(SystemClock),
        randomness: Arc::new(ScriptedRandomness::new(invented_bytes(195, 8_000_000))),
    };
    let rows = measure_feeds(&servers, &ports, &short()).await;
    let ids: Vec<&str> = rows.iter().map(|row| row.id).collect();
    assert_eq!(ids, ["STO-12.8", "STO-12.11", "STO-12.13"]);
    let (lines, _) = report(&rows);
    assert_eq!(lines.len(), 6, "{lines:#?}");
    let measured = [
        "STO-12.8 measured: ",
        "STO-12.11 measured: ",
        "STO-12.13 measured: per server ",
    ];
    for (place, (id, prefix)) in ids.iter().zip(measured).enumerate() {
        assert!(is_verdict(&lines[2 * place], id), "{lines:#?}");
        assert!(lines[2 * place + 1].starts_with(prefix), "{lines:#?}");
    }
}
