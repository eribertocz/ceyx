//! The turns of Maintenance of the server (STO-7.4, CON-53.3): once the index is loaded, each
//! work that is due has its step, and nothing is done twice.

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
