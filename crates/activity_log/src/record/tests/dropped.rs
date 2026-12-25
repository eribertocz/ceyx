//! A request dropped while it writes the records of others too, at each point it waits at: no
//! record that waited is lost or written twice (STO-3.17, STO-8.1).

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};
use std::time::Duration;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument};

use super::{act_of, recorder, records};
use crate::chain::tests::slow_store::{SlowStore, dropped_after};
use crate::chain::tests::{MemoryStore, Ports, assert_linked, step_name};
use crate::record::{Ended, RecordedAct};

/// More polls than any write of these tests needs.
const MOST_POLLS: usize = 60;

/// How many records of `chain` are of `act`.
fn times(chain: &[ActivityRecordDocument], act: ActivityRecordAct) -> usize {
    chain.iter().filter(|record| record.act == act).count()
}

#[tokio::test]
async fn sto_3_17_a_request_dropped_while_it_writes_loses_no_record_that_waited() {
    for polls in 1..MOST_POLLS {
        let store = SlowStore::default();
        let ports = Ports::new(1);
        let recorder = recorder(&ports, &store);
        let signed_in = act_of(RecordedAct::SignIn, None);
        recorder.ended(&signed_in, Ended::Done).await.unwrap();
        let (ends, leaves) = (
            act_of(RecordedAct::SessionsEnded, None),
            act_of(RecordedAct::SignOut, None),
        );
        let mut context = Context::from_waker(Waker::noop());
        // The first request holds the writer, so the records of the other two wait for it: the
        // second one writes both, and is dropped.
        let mut first = Box::pin(recorder.ended(&signed_in, Ended::Done));
        assert!(first.as_mut().poll(&mut context).is_pending());
        let mut dropped = Box::pin(recorder.ended(&leaves, Ended::Done));
        assert!(dropped.as_mut().poll(&mut context).is_pending());
        let mut waits = pin!(recorder.ended(&ends, Ended::Done));
        assert!(waits.as_mut().poll(&mut context).is_pending());
        first.await.unwrap();
        for _ in 0..polls {
            if dropped.as_mut().poll(&mut context).is_ready() {
                break;
            }
        }
        drop(dropped);
        waits.await.unwrap();
        let chain = records(&store.inner).await;
        assert_linked(&chain);
        assert_eq!(times(&chain, ActivityRecordAct::ChainOpened), 1);
        assert_eq!(times(&chain, ActivityRecordAct::SignIn), 2, "{polls}");
        assert_eq!(
            times(&chain, ActivityRecordAct::SessionsEnded),
            1,
            "{polls}"
        );
        assert_eq!(times(&chain, ActivityRecordAct::SignOut), 1, "{polls}");
    }
}

#[tokio::test]
async fn sto_3_17_a_record_whose_step_arrives_late_is_written_once() {
    let store = SlowStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let signed_in = act_of(RecordedAct::SignIn, None);
    recorder.ended(&signed_in, Ended::Done).await.unwrap();
    store.lose_next_create_of(&step_name("2026-06-30", 2));
    let leaves = act_of(RecordedAct::SignOut, None);
    assert!(!dropped_after(
        MOST_POLLS,
        recorder.ended(&leaves, Ended::Done)
    ));
    recorder.ended(&signed_in, Ended::Done).await.unwrap();
    let chain = records(&store.inner).await;
    assert_linked(&chain);
    assert_eq!(times(&chain, ActivityRecordAct::SignOut), 1);
    assert_eq!(times(&chain, ActivityRecordAct::SignIn), 2);
}

#[tokio::test]
async fn sto_3_17_con_15_9_a_sum_of_refusals_whose_write_failed_is_written_with_the_next_record() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let act = act_of(RecordedAct::SessionsEnded, None);
    let refusal = Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND);
    for _ in 0..12 {
        recorder.refused(&act, &refusal).await.unwrap();
    }
    ports.clock.advance(Duration::from_mins(1));
    store.fail_next_create_of(&step_name("2026-06-30", 11));
    let signed_in = act_of(RecordedAct::SignIn, None);
    let failed = recorder.ended(&signed_in, Ended::Done).await.unwrap_err();
    assert_eq!(failed.code_text(), "CYX_ACT_UNAVAILABLE");
    recorder.ended(&signed_in, Ended::Done).await.unwrap();
    let chain = records(&store).await;
    assert_linked(&chain);
    assert_eq!(times(&chain, ActivityRecordAct::RefusalsSummed), 1);
    assert_eq!(times(&chain, ActivityRecordAct::SignIn), 1);
}
