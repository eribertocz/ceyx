//! The turns of Maintenance of the server (STO-7.4, CON-53.3): once the index is loaded, each
//! work that is due has its step, and nothing is done twice.

use std::time::Duration;

use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::work::{Work, read_work};
use ceyx_web_door::admin::HealthPorts;

use super::folder;
use super::library::{block_on, server};
use crate::server::handlers::ServerPorts;
use crate::server::rounds::follow_feeds;
use crate::server::turns::turns_once;

#[test]
fn con_53_3_the_turns_that_are_due_are_taken_once_each() {
    let (server, _) = server(&folder("maintenance-turns"), "", false);
    let shared = server.shared;
    block_on(async {
        tokio::spawn(follow_feeds(shared, false));
        server.round().await;
        assert_eq!(shared.library.index.states().unwrap().len(), 0);
        let mut last = Vec::new();
        for _ in 0..2 {
            turns_once(shared).await;
            server.round().await;
            let mut steps = Vec::new();
            for work in [
                Work::DayClose,
                Work::Snapshots,
                Work::Cleaning,
                Work::Verification,
            ] {
                let held = read_work(shared.store, work).await.unwrap();
                steps.push(held.last().map(|step| step.number().get()));
            }
            last.push(steps);
        }
        assert_eq!(last[0], last[1], "no turn is due again at once");
        assert!(last[0][0].is_some(), "the day before is closed: {last:?}");
        assert!(last[0][1].is_some(), "a snapshot is written: {last:?}");
        let observed = ServerPorts(shared).observed().await.unwrap();
        assert_eq!(observed.damage, []);
    });
}

#[test]
fn con_15_8_sto_8_5_the_records_a_turn_of_cleaning_removed_are_recorded_once() {
    let (server, _) = server(&folder("maintenance-removed"), "", false);
    let shared = server.shared;
    let recorder = &shared.recorder;
    block_on(async {
        recorder.records_removed(1).await.unwrap();
        recorder.close().await.unwrap();
        // The day of the first record is closed, and then passes its keeping time.
        for days in [1, 401, 2] {
            server.clock.advance(Duration::from_hours(24 * days));
            turns_once(shared).await;
        }
        let mut count = 0;
        for name in shared.store.list("activity/").await.unwrap() {
            if let ReadOutcome::Found(bytes) = shared.store.read(&name, 5_000_000).await.unwrap() {
                let text = String::from_utf8_lossy(&bytes).into_owned();
                count += text.matches("\"act\":\"records_removed\"").count();
            }
        }
        assert_eq!(count, 1, "the first record went with its day");
    });
}

#[test]
fn sto_7_8_no_turn_is_taken_once_the_server_left_its_feed() {
    let (server, _) = server(&folder("maintenance-left"), "", false);
    let shared = server.shared;
    block_on(async {
        *shared.feed.write().await = None;
        turns_once(shared).await;
        let held = read_work(shared.store, Work::Cleaning).await.unwrap();
        assert!(held.last().is_none());
    });
}
