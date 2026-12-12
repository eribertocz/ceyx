//! The store of an author: the delay, the lost answers and the count of requests (STO-12.1,
//! STO-12.3, STO-12.4).

use std::sync::Arc;

use ceyx_clock_and_randomness::ScriptedRandomness;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome};

use super::{ImmediateClock, MemoryStore, invented_bytes};
use crate::delayed_store::{DelayedStore, Requests};

/// The number of "create" sent.
const CREATES: usize = 10_000;

/// The bytes of a draw of 4 bytes that loses the answer, and of one that keeps it.
const LOST: [u8; 4] = [0, 0, 0, 0];

/// The bytes of a draw of 4 bytes that keeps the answer.
const KEPT: [u8; 4] = [0xff, 0xff, 0xff, 0xff];

/// Whether create `index` is scripted to lose its answer: one in a hundred.
fn scripted_lost(index: usize) -> bool {
    index % 100 == 37
}

/// The bytes of [`CREATES`] creates: for each, 8 bytes of its delay, then 4 of its draw.
fn scripted_bytes() -> Vec<u8> {
    let delays = invented_bytes(0x0bad_cafe_0000_0001, CREATES * 8);
    let mut bytes = Vec::with_capacity(CREATES * 12);
    for index in 0..CREATES {
        bytes.extend_from_slice(&delays[index * 8..index * 8 + 8]);
        bytes.extend_from_slice(if scripted_lost(index) { &LOST } else { &KEPT });
    }
    bytes
}

#[tokio::test]
async fn sto_12_3_exactly_the_scripted_1_percent_of_created_answers_are_lost_after_the_write() {
    let inner = Arc::new(MemoryStore::default());
    let clock = Arc::new(ImmediateClock::new());
    let randomness = Arc::new(ScriptedRandomness::new(scripted_bytes()));
    let store = DelayedStore::new(inner.clone(), clock.clone(), randomness);
    let mut lost = Vec::new();
    for index in 0..CREATES {
        let name = ObjectName::new(&format!("drafts/d_load/{index:06}")).unwrap();
        let outcome = store.create(&name, vec![7; 10]).await.unwrap();
        if outcome == CreateOutcome::Unclear {
            lost.push(index);
            let written = inner.read(&name, 10).await.unwrap();
            assert_eq!(written, ReadOutcome::Found(vec![7; 10]));
        } else {
            assert_eq!(outcome, CreateOutcome::Created);
        }
    }
    let expected: Vec<usize> = (0..CREATES).filter(|index| scripted_lost(*index)).collect();
    assert_eq!(lost, expected);
    assert_eq!(lost.len(), CREATES / 100);
    assert_eq!(clock.sleeps.lock().unwrap().len(), CREATES);
    let requests = store.requests();
    assert_eq!(requests.creates, 10_000);
    assert_eq!(requests.bytes_sent, 100_000);
    assert_eq!(requests.lost_answers, 100);
}

#[tokio::test]
async fn sto_12_4_every_request_is_counted_by_kind_with_its_bytes() {
    let inner = Arc::new(MemoryStore::default());
    let clock = Arc::new(ImmediateClock::new());
    let mut bytes = invented_bytes(9, 8);
    bytes.extend_from_slice(&KEPT);
    bytes.extend(invented_bytes(10, 8 * 5));
    let store = DelayedStore::new(
        inner,
        clock.clone(),
        Arc::new(ScriptedRandomness::new(bytes)),
    );
    let name = ObjectName::new("drafts/d_load/000001").unwrap();
    let absent = ObjectName::new("drafts/d_load/000002").unwrap();
    store.create(&name, vec![1; 25]).await.unwrap();
    store.create(&name, vec![1; 25]).await.unwrap();
    store.read(&name, 100).await.unwrap();
    store.read(&absent, 100).await.unwrap();
    store.list("drafts/").await.unwrap();
    store.delete(&absent).await.unwrap();
    let expected = Requests {
        creates: 2,
        reads: 2,
        lists: 1,
        deletes: 1,
        bytes_sent: 50,
        bytes_received: 25,
        lost_answers: 0,
    };
    assert_eq!(store.requests(), expected);
    assert_eq!(expected.total(), 6);
    assert_eq!(clock.sleeps.lock().unwrap().len(), 6);
}
