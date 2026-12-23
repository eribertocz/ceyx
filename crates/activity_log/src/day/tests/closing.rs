//! Closing the chains of a day and the day itself (STO-7.4, STO-8.3, STO-8.4, CON-15.11,
//! CON-15.12).

use std::sync::{Arc, Mutex};

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOnKind, ActivityRecordActingKind,
};
use tracing::Dispatch;
use tracing::subscriber::NoSubscriber;

use super::{Collector, Events, NothingCondemned, OTHER_SERVER, key, keys, steps_of};
use crate::chain::tests::{MemoryStore, Ports, groups_of, identity, server};
use crate::day::{close_day, close_open_chains, join_day, read_digests};
use crate::record::tests::{act_of, recorder};
use crate::record::{Ended, RecordedAct};
use crate::verify::tests::kept;
use crate::verify::verify_days;

/// Server 1 records `count` sign-ins on 2026-06-30 and leaves its chain open.
async fn left_open(store: &MemoryStore, ports: &Ports, count: usize) {
    let recorder = recorder(ports, store);
    for _ in 0..count {
        recorder
            .ended(&act_of(RecordedAct::SignIn, None), Ended::Done)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn con_15_11_sto_8_3_a_chain_left_open_is_closed_by_another_servers_day_close() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    left_open(&store, &ports, 3).await;
    let closer = Ports::new(2);
    closer.to_july_1();
    let chains = close_open_chains(&steps_of(&closer, &store, OTHER_SERVER), "2026-06-30")
        .await
        .unwrap();
    let records = groups_of(&store, "2026-06-30").await.concat();
    let closing = records.last().unwrap();
    assert_eq!(closing.act, ActivityRecordAct::ChainClosed);
    assert_eq!(closing.count.map(SafeInteger::get), Some(4));
    assert_eq!(closing.actor.kind, ActivityRecordActingKind::System);
    assert_eq!(
        closing
            .actor
            .server
            .as_ref()
            .map(ceyx_contracts::generated::Uuid::as_str),
        Some(OTHER_SERVER)
    );
    let object = closing.object.as_ref().unwrap();
    assert_eq!(object.kind, ActivityRecordActedOnKind::Log);
    assert_eq!(
        object.id.as_deref(),
        Some("activity/2026-06-30/01938f2a-0000-7000-8000-000000000001")
    );
    assert_eq!(chains.len(), 1);
    assert_eq!((chains[0].server.clone(), chains[0].count), (server(), 4));
    assert_eq!(chains[0].head, identity(closing));
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    close_day(&steps, "2026-06-30", &chains, &key())
        .await
        .unwrap();
    let findings = verify_days(&store, &keys(), "2026-06-30", "2026-06-30", kept(1))
        .await
        .unwrap();
    assert_eq!(findings, []);
}

#[tokio::test]
async fn con_15_12_sto_7_4_two_servers_close_the_same_day_and_one_digest_is_read() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    left_open(&store, &ports, 2).await;
    let first = Ports::new(2);
    let second = Ports::new(3);
    first.to_july_1();
    second.to_july_1();
    let first_steps = steps_of(&first, &store, OTHER_SERVER);
    let second_steps = steps_of(&second, &store, "01938f2a-0000-7000-8000-000000000003");
    let chains_first = close_open_chains(&first_steps, "2026-06-30").await.unwrap();
    let chains_second = close_open_chains(&second_steps, "2026-06-30")
        .await
        .unwrap();
    assert_eq!(chains_first, chains_second);
    let joined_first = join_day(&first_steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    let joined_second = join_day(&second_steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    assert_eq!(joined_first, joined_second);
    let digest_first = close_day(&first_steps, "2026-06-30", &chains_first, &key())
        .await
        .unwrap();
    let digest_second = close_day(&second_steps, "2026-06-30", &chains_second, &key())
        .await
        .unwrap();
    assert_eq!(digest_first, digest_second);
    assert_eq!(read_digests(&store).await.unwrap().len(), 1);
    let findings = verify_days(&store, &keys(), "2026-06-30", "2026-06-30", kept(1))
        .await
        .unwrap();
    assert_eq!(findings, []);
}

#[tokio::test]
async fn sto_8_4_con_15_12_each_digest_names_the_checksum_of_the_one_before() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    left_open(&store, &ports, 1).await;
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    for day in ["2026-06-29", "2026-06-30"] {
        let chains = close_open_chains(&steps, day).await.unwrap();
        join_day(&steps, day, &NothingCondemned).await.unwrap();
        close_day(&steps, day, &chains, &key()).await.unwrap();
    }
    let digests = read_digests(&store).await.unwrap();
    assert_eq!(digests.len(), 2);
    assert_eq!(digests[0].1.previous, None);
    assert_eq!(digests[0].1.chains.as_deref().map(<[_]>::len), Some(0));
    assert_eq!(
        digests[1].1.previous.as_ref(),
        Some(&digests[0].0.document().checksum)
    );
    assert_eq!(digests[1].1.act, ActivityRecordAct::DayClosed);
    assert!(
        digests[1]
            .1
            .signature
            .as_deref()
            .is_some_and(|jws| jws.split('.').count() == 3)
    );
}

#[tokio::test]
async fn con_15_12_the_day_close_writes_one_line_with_the_event_activity_day_closed() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    left_open(&store, &ports, 1).await;
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    let chains = close_open_chains(&steps, "2026-06-30").await.unwrap();
    join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    let events: Events = Arc::new(Mutex::new(Vec::new()));
    let _second = Dispatch::new(NoSubscriber::default());
    let guard = tracing::subscriber::set_default(Collector(Arc::clone(&events)));
    close_day(&steps, "2026-06-30", &chains, &key())
        .await
        .unwrap();
    close_day(&steps, "2026-06-30", &chains, &key())
        .await
        .unwrap();
    drop(guard);
    let lines: Vec<_> = events
        .lock()
        .unwrap()
        .iter()
        .filter(|fields| {
            fields
                .iter()
                .any(|(name, value)| name == "event" && value == "activity_day_closed")
        })
        .cloned()
        .collect();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains(&("day".to_owned(), "2026-06-30".to_owned())));
}
