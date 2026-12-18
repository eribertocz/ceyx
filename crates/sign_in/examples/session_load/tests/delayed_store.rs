//! The store of a server: the delay and the count of requests (STO-12.1, STO-12.14).

use std::sync::Arc;

use ceyx_storage::store::{ObjectName, ObjectStore};

use super::{MemoryStore, MovingClock, invented_bytes};
use crate::delayed_store::{DelayedStore, Requests};
use ceyx_clock_and_randomness::{Clock, ScriptedRandomness};

#[tokio::test]
async fn sto_12_14_every_request_is_counted_by_kind_and_between_two_moments() {
    let clock = Arc::new(MovingClock::new());
    let randomness = Arc::new(ScriptedRandomness::new(invented_bytes(9, 8 * 6)));
    let store = DelayedStore::new(Arc::new(MemoryStore::default()), clock.clone(), randomness);
    let name = ObjectName::new("sessions/load/000001").unwrap();
    let start = clock.monotonic();
    store.create(&name, vec![1; 25]).await.unwrap();
    let before = store.requests();
    store.create(&name, vec![1; 25]).await.unwrap();
    store.read(&name, 100).await.unwrap();
    store.read(&name, 100).await.unwrap();
    store.list("sessions/").await.unwrap();
    store.delete(&name).await.unwrap();
    let since = store.requests().since(&before);
    let expected = Requests {
        creates: 1,
        reads: 2,
        lists: 1,
        deletes: 1,
    };
    assert_eq!(since, expected);
    assert_eq!(since.total(), 5);
    assert_eq!(since.reading(), 3);
    assert_eq!(store.requests().total(), 6);
    assert!(clock.monotonic().duration_since(start).unwrap() > std::time::Duration::ZERO);
}

#[tokio::test]
async fn sto_12_1_a_request_without_bytes_for_its_delay_fails_and_is_not_counted() {
    let store = DelayedStore::new(
        Arc::new(MemoryStore::default()),
        Arc::new(MovingClock::new()),
        Arc::new(ScriptedRandomness::new(Vec::new())),
    );
    assert!(store.list("sessions/").await.is_err());
    assert_eq!(store.requests(), Requests::default());
}
