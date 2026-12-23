//! A chain closed by the day-close work, and a step of the chain someone else damaged
//! (STO-8.3, STO-8.6, CON-15.4, CON-41.1).

use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::error::RetryAfterSeconds;
use ceyx_contracts::generated::{
    ActivityGroupContract, ActivityGroupDocument, ActivityRecordAct, ActivityRecordDocument,
    StepBody, Uuid, write_activity_group,
};
use ceyx_storage::sequence::{NewStep, StepHolding, StepWriter, end_of};

use super::{MemoryStore, Ports, chain_of, code, groups_of, identity, sign_in, sign_ins, steps_of};
use crate::chain::ChainWriter;

/// The body of a step holding `records` as one `ceyx.activity_group`.
fn group_body(records: Vec<ActivityRecordDocument>) -> StepBody {
    let group = ActivityGroupDocument {
        contract: ActivityGroupContract::CeyxActivityGroup,
        contract_version: "1.0.0".to_owned(),
        records,
    };
    StepBody {
        contract: "ceyx.activity_group".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: write_activity_group(&group),
    }
}

/// Another server, which is not the one whose chain it is.
const OTHER_SERVER: &str = "01938f2a-0000-7000-8000-000000000002";

/// Another writer puts `body` at the next number of the chain of 2026-06-30.
async fn put_next(store: &MemoryStore, body: StepBody) {
    let ports = Ports::new(2);
    let other = StepWriter {
        server: Uuid::parse(OTHER_SERVER).unwrap(),
        ..ports.steps(store)
    };
    let chain = chain_of("2026-06-30");
    let last = end_of(store, &chain).await.unwrap();
    let step = NewStep {
        holding: StepHolding::Change(body),
        record_id: None,
        claim: None,
    };
    other.write(&chain, last.as_ref(), step).await.unwrap();
}

/// The day-close work closes the chain of 2026-06-30, after its `records` records, and answers
/// its `chain_closed`.
async fn close_by_day_close(store: &MemoryStore, records: i64) -> ActivityRecordDocument {
    let last = groups_of(store, "2026-06-30").await.concat().pop().unwrap();
    let mut closed = sign_in(9);
    closed.act = ActivityRecordAct::ChainClosed;
    closed.count = SafeInteger::new(records);
    closed.previous = Some(identity(&last));
    put_next(store, group_body(vec![closed.clone()])).await;
    closed
}

#[tokio::test]
async fn sto_8_3_a_write_after_the_day_close_fails_and_the_next_opens_the_new_day() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
    let closed = close_by_day_close(&store, 3).await;
    ports.to_july_1();
    let late = writer.write(sign_ins(4)).await;
    assert_eq!(
        (late.written, code(late.failure.as_ref())),
        (0, Some("CYX_ACT_UNAVAILABLE"))
    );
    assert_eq!(
        late.failure
            .unwrap()
            .retry_after_seconds()
            .map(RetryAfterSeconds::get),
        Some(5)
    );
    assert_eq!(steps_of(&store, "2026-06-30").await.len(), 2);
    assert!(steps_of(&store, "2026-07-01").await.is_empty());
    let next = writer.write(sign_ins(1)).await;
    assert_eq!((next.written, next.failure), (1, None));
    let july = groups_of(&store, "2026-07-01").await;
    assert_eq!(july[0][0].act, ActivityRecordAct::ChainOpened);
    assert_eq!(july[0][0].previous.as_ref(), Some(&identity(&closed)));
}

#[tokio::test]
async fn sto_8_6_after_the_day_close_every_write_of_that_day_writes_nothing() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
    close_by_day_close(&store, 3).await;
    for _ in 0..3 {
        let report = writer.write(sign_ins(2)).await;
        assert_eq!(
            (report.written, code(report.failure.as_ref())),
            (0, Some("CYX_ACT_UNAVAILABLE"))
        );
    }
    writer.close().await.unwrap();
    assert_eq!(steps_of(&store, "2026-06-30").await.len(), 2);
}

#[tokio::test]
async fn sto_8_3_con_41_1_a_taken_step_without_chain_closed_is_corrupt() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(sign_ins(1)).await;
    let mut other = sign_in(7);
    other.previous = Some(identity(&sign_in(0)));
    put_next(&store, group_body(vec![other])).await;
    let report = writer.write(sign_ins(1)).await;
    assert_eq!(
        (report.written, code(report.failure.as_ref())),
        (0, Some("CYX_STO_CORRUPT"))
    );
}

#[tokio::test]
async fn con_41_1_a_taken_step_whose_body_is_not_an_activity_group_is_corrupt() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(sign_ins(1)).await;
    let entry = StepBody {
        contract: "ceyx.entry".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: Node::Object(vec![
            ("contract".to_owned(), Node::Text("ceyx.entry".to_owned())),
            (
                "contract_version".to_owned(),
                Node::Text("1.0.0".to_owned()),
            ),
        ]),
    };
    put_next(&store, entry).await;
    let report = writer.write(sign_ins(1)).await;
    assert_eq!(
        (report.written, code(report.failure.as_ref())),
        (0, Some("CYX_STO_CORRUPT"))
    );
}
