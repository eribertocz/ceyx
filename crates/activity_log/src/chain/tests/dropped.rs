//! A write dropped before it ended, at each point it waits at, and the writes after it (STO-3.17,
//! STO-3.9).

use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument, Uuid};

use super::slow_store::{SlowStore, dropped_after};
use super::{Ports, assert_linked, groups_of, sign_in, step_name};
use crate::chain::ChainWriter;

/// More polls than any write of these tests needs.
const MOST_POLLS: usize = 60;

/// The sign-in record of person `number`, with an identifier of its own.
fn record(number: usize) -> ActivityRecordDocument {
    let mut record = sign_in(number);
    let identifier = format!("0193a1b2-7c3d-7e4f-8a5b-{number:012}");
    record.record_id = Uuid::parse(&identifier).unwrap();
    record
}

/// How many records of `chain` are the one of person `number`.
fn times(chain: &[ActivityRecordDocument], number: usize) -> usize {
    let identifier = record(number).record_id;
    let is_it = |written: &&ActivityRecordDocument| written.record_id == identifier;
    chain.iter().filter(is_it).count()
}

/// Checks that `chain` opens once, that each record names the one before, and that it holds the
/// records of the `written` people once each and that of the `dropped` one at most once.
fn assert_whole(chain: &[ActivityRecordDocument], written: &[usize], dropped: usize) {
    assert_linked(chain);
    let opened = |record: &&ActivityRecordDocument| record.act == ActivityRecordAct::ChainOpened;
    assert_eq!(chain.iter().filter(opened).count(), 1);
    for number in written {
        assert_eq!(times(chain, *number), 1, "person {number}");
    }
    assert!(times(chain, dropped) <= 1);
}

#[tokio::test]
async fn sto_3_17_sto_3_9_a_write_dropped_at_any_point_leaves_the_chain_right_for_the_next_one() {
    for before in [0, 1] {
        let mut ended = false;
        for polls in 1..MOST_POLLS {
            let store = SlowStore::default();
            let ports = Ports::new(1);
            let mut writer = ChainWriter::new(ports.steps(&store));
            let first: Vec<_> = (0..before).map(record).collect();
            assert_eq!(writer.write(first).await.failure, None);
            ended = dropped_after(polls, writer.write(vec![record(7)]));
            let report = writer.write(vec![record(8)]).await;
            assert_eq!((report.written, report.failure), (1, None), "{polls}");
            writer.close().await.unwrap();
            let chain = groups_of(&store.inner, "2026-06-30").await.concat();
            let written: Vec<usize> = (0..before).chain([8]).collect();
            assert_whole(&chain, &written, 7);
            assert_eq!(chain.last().unwrap().act, ActivityRecordAct::ChainClosed);
            if ended {
                break;
            }
        }
        assert!(ended, "the last write dropped had ended");
    }
}

#[tokio::test]
async fn sto_3_17_sto_8_3_a_close_dropped_at_any_point_leaves_the_next_day_right() {
    let mut ended = false;
    for polls in 1..MOST_POLLS {
        let store = SlowStore::default();
        let ports = Ports::new(1);
        let mut writer = ChainWriter::new(ports.steps(&store));
        writer.write(vec![record(1)]).await;
        ended = dropped_after(polls, writer.close());
        ports.to_july_1();
        let report = writer.write(vec![record(8)]).await;
        assert_eq!((report.written, report.failure), (1, None), "{polls}");
        let june = groups_of(&store.inner, "2026-06-30").await.concat();
        assert_whole(&june, &[1], 7);
        let closed =
            |record: &&ActivityRecordDocument| record.act == ActivityRecordAct::ChainClosed;
        assert_eq!(june.iter().filter(closed).count(), 1);
        let july = groups_of(&store.inner, "2026-07-01").await.concat();
        assert_whole(&july, &[8], 7);
        assert_eq!(
            july[0].previous.as_ref(),
            Some(&super::identity(june.last().unwrap()))
        );
        if ended {
            break;
        }
    }
    assert!(ended, "the last close dropped had ended");
}

#[tokio::test]
async fn sto_3_17_a_step_that_arrives_after_its_write_was_dropped_is_followed_not_damaged() {
    let store = SlowStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(vec![record(1)]).await;
    store.lose_next_create_of(&step_name("2026-06-30", 2));
    assert!(!dropped_after(MOST_POLLS, writer.write(vec![record(7)])));
    let report = writer.write(vec![record(8)]).await;
    assert_eq!((report.written, report.failure), (1, None));
    store.lose_next_create_of(&step_name("2026-06-30", 4));
    assert!(!dropped_after(MOST_POLLS, writer.write(vec![record(9)])));
    writer.close().await.unwrap();
    let chain = groups_of(&store.inner, "2026-06-30").await.concat();
    assert_whole(&chain, &[1, 7, 8, 9], 10);
    assert_eq!(chain.last().unwrap().act, ActivityRecordAct::ChainClosed);
}
