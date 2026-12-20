//! Closing a chain, at a stop and at a change of day (STO-8.3, STO-8.6, CON-15.11).

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::generated::ActivityRecordAct;

use super::{MemoryStore, Ports, assert_linked, groups_of, identity, sign_ins, step_name};
use crate::chain::ChainWriter;

#[tokio::test]
async fn con_15_11_two_records_then_close_append_chain_closed_with_count_3_and_no_object() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(2)).await.written, 2);
    writer.close().await.unwrap();
    let groups = groups_of(&store, "2026-06-30").await;
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[1].len(), 1);
    let closed = &groups[1][0];
    assert_eq!(closed.act, ActivityRecordAct::ChainClosed);
    assert_eq!(closed.count.map(SafeInteger::get), Some(3));
    assert_eq!(closed.previous.as_ref(), Some(&identity(&groups[0][2])));
    assert_eq!(closed.object, None);
    let opened = groups[0][0].object.as_ref().unwrap();
    assert_eq!(
        opened.id.as_deref(),
        Some("activity/2026-06-30/01938f2a-0000-7000-8000-000000000001")
    );
}

#[tokio::test]
async fn sto_8_3_close_without_an_open_chain_writes_nothing() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.close().await.unwrap();
    assert!(store.names().is_empty());
    writer.write(sign_ins(1)).await;
    writer.close().await.unwrap();
    writer.close().await.unwrap();
    assert_eq!(
        store.names(),
        [step_name("2026-06-30", 1), step_name("2026-06-30", 2)]
    );
}

#[tokio::test]
async fn sto_8_3_con_15_11_a_new_day_closes_the_chain_and_opens_one_naming_its_end() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(3)).await.written, 3);
    ports.to_july_1();
    let report = writer.write(sign_ins(2)).await;
    assert_eq!((report.written, report.failure), (2, None));
    let june = groups_of(&store, "2026-06-30").await;
    assert_eq!(june.len(), 2);
    let closed = &june[1][0];
    assert_eq!(closed.act, ActivityRecordAct::ChainClosed);
    assert_eq!(closed.count.map(SafeInteger::get), Some(4));
    assert_linked(&june.concat());
    let july = groups_of(&store, "2026-07-01").await;
    assert_eq!(july.len(), 1);
    let opened = &july[0][0];
    assert_eq!(opened.act, ActivityRecordAct::ChainOpened);
    assert_eq!(opened.previous.as_ref(), Some(&identity(closed)));
    assert_eq!(opened.at.as_str(), "2026-07-01T00:00:05.000Z");
    assert_eq!(july[0].len(), 3);
    assert_linked(&july[0]);
}
