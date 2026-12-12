//! The whole run on a store in memory, with sleeps that end at once (STO-12.3, STO-12.4).
//! Time does not move, so the interleaving of the shared draft is not that of the measurement:
//! its bound of STO-12.4 is checked on the own drafts only.

use std::sync::Arc;

use ceyx_clock_and_randomness::ScriptedRandomness;
use ceyx_contracts::generated::Uuid;
use ceyx_storage::store::ObjectStore;

use super::{ImmediateClock, MemoryStore, invented_bytes};
use crate::measure::measure;
use crate::servers::{Ports, Server};
use crate::verdict::{verdict_of_requests, verdict_of_saves};

/// The edits of each author in the test, enough for snapshots (every 50 edits) and lost
/// answers.
const EDITS_OF_THE_TEST: usize = 60;

/// A server of the test on `store`, with an invented identity.
fn server(store: &Arc<MemoryStore>, number: u32) -> Server {
    Server {
        store: Arc::clone(store) as Arc<dyn ObjectStore>,
        identity: Uuid::parse(&format!("0193a000-0000-7000-8000-{number:012}")).unwrap(),
    }
}

#[tokio::test]
async fn sto_12_3_sto_12_4_fifty_authors_saving_60_edits_on_a_store_in_memory_pass_sto_12_3() {
    let store = Arc::new(MemoryStore::default());
    let servers = [server(&store, 1), server(&store, 2), server(&store, 3)];
    let reader = server(&store, 4);
    let ports = Ports {
        clock: Arc::new(ImmediateClock::new()),
        randomness: Arc::new(ScriptedRandomness::new(invented_bytes(77, 2_000_000))),
    };
    let tally = measure(&servers, &reader, &ports, EDITS_OF_THE_TEST).await;
    assert!(tally.failures.is_empty(), "{:?}", tally.failures);
    assert_eq!(tally.authors.len(), 50);
    assert_eq!(tally.stored_keys.len(), 46);
    let saves = verdict_of_saves(&tally);
    assert!(saves.failures.is_empty(), "{:?}", saves.failures);
    let own: Vec<_> = tally
        .authors
        .iter()
        .filter(|author| !author.shared)
        .collect();
    let own_requests: u64 = own.iter().map(|author| author.requests.total()).sum();
    let own_saved: u64 = own.iter().map(|author| author.saved.len() as u64).sum();
    assert!(
        own_requests * 10 <= own_saved * 12,
        "{own_requests} for {own_saved}"
    );
    let requests = verdict_of_requests(&tally);
    assert_eq!(requests.details.len(), 50);
    let lost: u64 = tally
        .authors
        .iter()
        .map(|author| author.requests.lost_answers)
        .sum();
    assert!(lost > 0, "{}", saves.measured);
    let servers_of_the_shared_draft: std::collections::BTreeSet<usize> = tally
        .authors
        .iter()
        .filter(|author| author.shared)
        .flat_map(|author| author.saved.iter().map(|edit| edit.server))
        .collect();
    assert!(servers_of_the_shared_draft.len() >= 2);
}
