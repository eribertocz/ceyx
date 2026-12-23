//! Writing the waiting records in groups (STO-2.3, STO-8.1, STO-8.6, CON-15.4, CON-41.1).

use std::sync::Arc;

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOnKind, ActivityRecordActingKind, ActivityRecordAfter,
    ActivityRecordBefore, ActivityRecordDoor, ActivityRecordOutcome, Identity,
};
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::store::{GuardedStore, ProofFuture, StoreProof, StoreProved};

use super::{
    MemoryStore, Ports, assert_linked, code, group_of, groups_of, identity, server, sign_in,
    sign_ins, step_name, steps_of, text_of,
};
use crate::chain::ChainWriter;

#[tokio::test]
async fn sto_8_6_2_500_records_are_steps_of_1_000_1_000_and_501_records() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    let report = writer.write(sign_ins(2_500)).await;
    assert_eq!(
        (report.written, code(report.failure.as_ref())),
        (2_500, None)
    );
    let groups = groups_of(&store, "2026-06-30").await;
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1_000, 1_000, 501]);
    let records: Vec<_> = groups.into_iter().flatten().collect();
    assert_eq!(records[0].act, ActivityRecordAct::ChainOpened);
    assert_eq!(records[0].previous, None);
    assert!(records[1..].iter().all(|record| record.previous.is_some()));
    assert_linked(&records);
    for (given, written) in sign_ins(2_500).iter().zip(&records[1..]) {
        let mut expected = given.clone();
        expected.previous.clone_from(&written.previous);
        assert_eq!(&expected, written);
    }
}

#[tokio::test]
async fn sto_2_3_the_chain_of_a_server_is_activity_day_server() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(sign_ins(1)).await;
    assert_eq!(store.names(), [step_name("2026-06-30", 1)]);
}

#[tokio::test]
async fn sto_8_6_the_chain_opened_record_is_the_system_record_of_its_server() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(sign_ins(1)).await;
    let opened = groups_of(&store, "2026-06-30").await[0][0].clone();
    assert_eq!(opened.actor.kind, ActivityRecordActingKind::System);
    assert_eq!(opened.actor.server, Some(server()));
    assert_eq!(opened.door, ActivityRecordDoor::Server);
    assert_eq!(opened.outcome, ActivityRecordOutcome::Done);
    assert_eq!(opened.at.as_str(), "2026-06-30T10:00:00.000Z");
    assert_eq!(opened.count, None);
    let object = opened.object.unwrap();
    assert_eq!(object.kind, ActivityRecordActedOnKind::Log);
    assert_eq!(
        object.id.as_deref(),
        Some("activity/2026-06-30/01938f2a-0000-7000-8000-000000000001")
    );
}

/// A record with `before` and `after` of 4 KiB each.
fn large(number: usize) -> ceyx_contracts::generated::ActivityRecordDocument {
    let mut record = sign_in(number);
    record.act = ActivityRecordAct::Rename;
    record.before = Some(ActivityRecordBefore {
        as_read: Node::Object(vec![("name".to_owned(), text_of(4_080))]),
    });
    record.after = Some(ActivityRecordAfter {
        as_read: Node::Object(vec![("name".to_owned(), text_of(4_080))]),
    });
    record
}

#[tokio::test]
async fn sto_8_6_a_group_takes_a_new_step_at_the_record_that_would_pass_1_mib() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    let report = writer.write((0..300).map(large).collect()).await;
    assert_eq!((report.written, report.failure), (300, None));
    let steps = steps_of(&store, "2026-06-30").await;
    assert!(steps.len() >= 3);
    let mut records = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let (group, bytes) = group_of(step);
        assert!(bytes <= 1_048_576);
        assert!(group.records.len() < 1_000);
        if let Some(next) = steps.get(index + 1) {
            let first_of_next = &group_of(next).0.records[0];
            let with_it = bytes + 1 + group_bytes_of(first_of_next);
            assert!(with_it > 1_048_576);
        }
        records.extend(group.records);
    }
    assert_eq!(records.len(), 301);
    assert_linked(&records);
}

/// The canonical size of `record`.
fn group_bytes_of(record: &ceyx_contracts::generated::ActivityRecordDocument) -> usize {
    let tree = ceyx_contracts::generated::write_activity_record(record);
    ceyx_contracts::document::canonical_bytes(&tree).len()
}

#[tokio::test]
async fn sto_8_1_con_15_4_a_failed_step_ends_the_write_and_the_next_write_follows_storage() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(1)).await.written, 1);
    store.fail_next_create_of(&step_name("2026-06-30", 3));
    let report = writer.write(sign_ins(1_500)).await;
    assert_eq!(report.written, 1_000);
    let failure = report.failure.unwrap();
    assert_eq!(failure.code_text(), "CYX_ACT_UNAVAILABLE");
    assert_eq!(
        failure.retry_after_seconds().map(RetryAfterSeconds::get),
        Some(5)
    );
    let next = writer.write(sign_ins(1)).await;
    assert_eq!((next.written, next.failure), (1, None));
    let groups = groups_of(&store, "2026-06-30").await;
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    assert_eq!(sizes, [2, 1_000, 1]);
    assert_linked(&groups.into_iter().flatten().collect::<Vec<_>>());
}

#[tokio::test]
async fn sto_8_1_a_step_that_fails_before_the_chain_has_one_leaves_it_unopened() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    store.fail_next_create_of(&step_name("2026-06-30", 1));
    let report = writer.write(sign_ins(2)).await;
    assert_eq!(
        (report.written, code(report.failure.as_ref())),
        (0, Some("CYX_ACT_UNAVAILABLE"))
    );
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
    let groups = groups_of(&store, "2026-06-30").await;
    assert_eq!(groups[0][0].act, ActivityRecordAct::ChainOpened);
    assert_eq!(groups[0][0].previous, None);
}

#[tokio::test]
async fn sto_8_6_a_record_given_with_previous_or_of_a_chain_act_is_internal() {
    let previous = Identity::parse(&format!("sha256:{}", "b".repeat(64))).unwrap();
    let mut with_previous = sign_in(1);
    with_previous.previous = Some(previous);
    for act in [
        ActivityRecordAct::ChainOpened,
        ActivityRecordAct::ChainClosed,
        ActivityRecordAct::DayClosed,
    ] {
        let mut chain_record = sign_in(2);
        chain_record.act = act;
        assert_refused(vec![sign_in(0), chain_record]).await;
    }
    assert_refused(vec![sign_in(0), with_previous]).await;
}

/// Writes `records` and checks the call is internal and writes nothing.
async fn assert_refused(records: Vec<ceyx_contracts::generated::ActivityRecordDocument>) {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    let report = writer.write(records).await;
    assert_eq!(
        (report.written, code(report.failure.as_ref())),
        (0, Some("CYX_INTERNAL"))
    );
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn con_41_1_every_written_step_is_a_change_holding_an_activity_group() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(sign_ins(1_200)).await;
    writer.write((0..10).map(large).collect()).await;
    writer.close().await.unwrap();
    let steps = steps_of(&store, "2026-06-30").await;
    assert_eq!(steps.len(), 4);
    for step in &steps {
        assert_eq!(step.record_id, None);
        assert_eq!(step.claim, None);
        let (group, _) = group_of(step);
        assert_eq!(group.contract_version, "1.0.0");
        assert!(
            group
                .records
                .iter()
                .all(|record| identity(record).as_str().len() == 71)
        );
    }
}

#[tokio::test]
async fn con_15_10_a_chain_belongs_to_one_server_and_one_day_in_the_order_of_previous() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
    ports.to_july_1();
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
    for day in ["2026-06-30", "2026-07-01"] {
        let records: Vec<_> = groups_of(&store, day).await.concat();
        assert_eq!(records[0].act, ActivityRecordAct::ChainOpened, "{day}");
        let sign_ins = records
            .iter()
            .filter(|record| record.act == ActivityRecordAct::SignIn);
        assert_eq!(sign_ins.count(), 2, "{day}");
        assert_linked(&records);
    }
    assert!(
        store
            .names()
            .iter()
            .all(|name| name.contains(&format!("/{}/", server().as_str())))
    );
}

/// A proof that ends with the outcome it holds.
struct Proof(Result<(), Failure>);

impl StoreProof for Proof {
    fn prove(&self) -> ProofFuture<'_> {
        let proved = StoreProved::undecided_clock(self.0);
        Box::pin(async move { proved })
    }
}

#[tokio::test]
async fn adm_6_6_sto_11_3_a_record_refused_by_the_read_only_mode_says_so() {
    let guarded = GuardedStore::new(Arc::new(MemoryStore::default()));
    let (ports, unused) = (Ports::new(1), MemoryStore::default());
    let mut writer = ChainWriter::new(StepWriter {
        store: &guarded,
        ..ports.steps(&unused)
    });
    assert_eq!(writer.write(sign_ins(1)).await.written, 1);
    let wait = RetryAfterSeconds::new(60).unwrap();
    let fails = Failure::retry_after(RetryAfterErrorCode::STO_NOT_SUPPORTED, wait);
    guarded.prove(&Proof(Err(fails))).await;
    let report = writer.write(sign_ins(2)).await;
    assert_eq!(
        (report.written, code(report.failure.as_ref())),
        (0, Some("CYX_STO_READ_ONLY"))
    );
    guarded.prove(&Proof(Ok(()))).await;
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
}
