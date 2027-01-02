//! The record of a receipt that did not verify (RCT-2.5).

use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordDoor, ActivityRecordOutcome, Uuid,
};

use super::{person, recorder, records, request};
use crate::chain::tests::{MemoryStore, Ports};

#[tokio::test]
async fn rct_2_5_a_receipt_that_does_not_verify_is_recorded_once_with_its_identifier() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let receipt = Uuid::parse("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a99").unwrap();
    let receipts = vec![receipt.clone()];
    recorder
        .receipt_failed(person(1), &request(), receipts)
        .await
        .unwrap();
    let records = records(&store).await;
    let found = records.iter().filter(|record| record.receipts.is_some());
    let found: Vec<_> = found.collect();
    let [record] = found.as_slice() else {
        panic!("one record of a receipt, not {}", found.len());
    };
    assert_eq!(record.act, ActivityRecordAct::ReceiptFailed);
    assert_eq!(record.outcome, ActivityRecordOutcome::Failed);
    assert_eq!(record.error.as_deref(), Some("CYX_RCT_INVALID"));
    assert_eq!(record.door, ActivityRecordDoor::Browser);
    assert_eq!(record.request_id, request());
    assert_eq!(record.receipts, Some(vec![receipt]));
    assert_eq!((record.count, &record.object), (None, &None));
}
