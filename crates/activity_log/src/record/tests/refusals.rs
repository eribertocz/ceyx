//! Refusals of a signed-in person: 10 recorded a minute, the others summed (CON-15.9).

use std::time::Duration;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActingKind, ActivityRecordOutcome,
};

use super::{act_of, person, recorder, records};
use crate::chain::tests::{MemoryStore, Ports};
use crate::record::{Actor, Ended, RecordedAct};

/// The refusal of the tests.
fn not_found() -> Failure {
    Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND)
}

#[tokio::test]
async fn con_15_9_fifty_refusals_in_one_minute_give_ten_refused_and_one_summed_with_40() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let act = act_of(RecordedAct::SessionsEnded, None);
    for _ in 0..50 {
        recorder.refused(&act, &not_found()).await.unwrap();
    }
    ports.clock.advance(Duration::from_mins(1));
    recorder
        .ended(&act_of(RecordedAct::SignIn, None), Ended::Done)
        .await
        .unwrap();
    let written = records(&store).await;
    let refused: Vec<_> = written
        .iter()
        .filter(|record| record.outcome == ActivityRecordOutcome::Refused)
        .filter(|record| record.act != ActivityRecordAct::RefusalsSummed)
        .collect();
    assert_eq!(refused.len(), 10);
    assert!(
        refused
            .iter()
            .all(|record| record.error.as_deref() == Some("CYX_HTTP_ROUTE_NOT_FOUND"))
    );
    let summed: Vec<_> = written
        .iter()
        .filter(|record| record.act == ActivityRecordAct::RefusalsSummed)
        .collect();
    assert_eq!(summed.len(), 1);
    assert_eq!(summed[0].count.map(SafeInteger::get), Some(40));
    assert_eq!(summed[0].actor.person.as_ref(), Some(&person(1)));
    assert_eq!(summed[0].outcome, ActivityRecordOutcome::Refused);
    assert_eq!(summed[0].error.as_deref(), Some("CYX_HTTP_ROUTE_NOT_FOUND"));
    assert_eq!(summed[0].object, None);
    assert_eq!(written.last().unwrap().act, ActivityRecordAct::SignIn);
}

#[tokio::test]
async fn con_15_9_each_person_and_each_minute_counts_on_its_own() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let first = act_of(RecordedAct::SessionsEnded, None);
    let mut second = first.clone();
    second.actor = Actor::Person(person(2));
    for _ in 0..12 {
        recorder.refused(&first, &not_found()).await.unwrap();
        recorder.refused(&second, &not_found()).await.unwrap();
    }
    ports.clock.advance(Duration::from_mins(1));
    recorder.refused(&first, &not_found()).await.unwrap();
    recorder.close().await.unwrap();
    let written = records(&store).await;
    let refused = written
        .iter()
        .filter(|record| record.outcome == ActivityRecordOutcome::Refused)
        .filter(|record| record.act != ActivityRecordAct::RefusalsSummed)
        .count();
    assert_eq!(refused, 21);
    let summed: Vec<i64> = written
        .iter()
        .filter(|record| record.act == ActivityRecordAct::RefusalsSummed)
        .filter_map(|record| record.count.map(SafeInteger::get))
        .collect();
    assert_eq!(summed, [2, 2]);
    assert_eq!(written.last().unwrap().act, ActivityRecordAct::ChainClosed);
}

#[tokio::test]
async fn con_15_9_refusals_of_another_actor_are_each_recorded() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let mut act = act_of(RecordedAct::Delete, None);
    act.actor =
        Actor::Operator(ceyx_contracts::generated::ActivityRecordActingCommand::StorageClean);
    act.door = crate::record::Door::Command;
    for _ in 0..12 {
        recorder.refused(&act, &not_found()).await.unwrap();
    }
    let written = records(&store).await;
    assert_eq!(written.len(), 13);
    assert!(
        written[1..]
            .iter()
            .all(|record| record.actor.kind == ActivityRecordActingKind::Operator)
    );
}
