//! The joined day (STO-8.2, CON-57, CON-58).

use std::time::Duration;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_contracts::generated::{
    ActivityDayDocument, ActivityDayRecordsItemDelivered, ActivityJoinedContract,
    ActivityJoinedDocument, ActivityRecordOutcome, Date, StepBody, read_activity_day,
    write_activity_joined,
};
use ceyx_storage::sequence::{ContentName, NewStep, SequenceName, StepHolding, read_content};
use ceyx_storage::store::ReadOutcome;
use ceyx_text::normalization::is_nfc;

use super::{NothingCondemned, OTHER_SERVER, id_of, item_step, steps_of};
use crate::chain::ChainWriter;
use crate::chain::tests::{MemoryStore, Ports, sign_ins};
use crate::day::{close_open_chains, join_day};
use crate::read::{Filters, read_page};
use crate::record::RecordedAct;
use crate::record::tests::{act_of, recorder, records};

/// The part named `sha256` and `generation`, read strictly.
async fn part(store: &MemoryStore, sha256: &str, generation: i64) -> ActivityDayDocument {
    let digest: Vec<u8> = (0..64)
        .step_by(2)
        .map(|place| u8::from_str_radix(&sha256[place..place + 2], 16).unwrap())
        .collect();
    let name = ContentName::new(
        digest.try_into().unwrap(),
        u32::try_from(generation).unwrap(),
    )
    .unwrap();
    let ReadOutcome::Found(bytes) = read_content(store, &name, 20_000_000).await.unwrap() else {
        panic!("no part");
    };
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(20_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        &bytes,
        ContractName::ActivityDay,
        &versions,
        limits,
        &is_nfc,
    )
    .unwrap();
    read_activity_day(&read).unwrap()
}

#[tokio::test]
async fn con_57_1_con_57_2_con_58_1_con_58_2_a_day_of_1_500_records_joins_in_two_parts() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(1_500)).await.written, 1_500);
    writer.close().await.unwrap();
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    close_open_chains(&steps, "2026-06-30").await.unwrap();
    let joined = join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    assert_eq!(joined.day.as_str(), "2026-06-30");
    assert_eq!(joined.count.get(), 1_502);
    assert_eq!(joined.parts.len(), 2);
    let first = part(
        &store,
        &joined.parts[0].sha256,
        joined.parts[0].generation.get(),
    )
    .await;
    let second = part(
        &store,
        &joined.parts[1].sha256,
        joined.parts[1].generation.get(),
    )
    .await;
    assert_eq!((first.records.len(), second.records.len()), (1_000, 502));
    assert_eq!(first.day.as_str(), "2026-06-30");
    let all: Vec<_> = first.records.iter().chain(&second.records).collect();
    for pair in all.windows(2) {
        let key = |item: &&ceyx_contracts::generated::ActivityDayRecordsItem| {
            (
                item.record.at.as_str().to_owned(),
                item.record.record_id.as_str().to_owned(),
            )
        };
        assert!(key(&pair[0]) <= key(&pair[1]));
    }
}

/// Joins 2026-06-30 as another server and answers its one part.
async fn only_part(store: &MemoryStore) -> ActivityDayDocument {
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, store, OTHER_SERVER);
    let joined = join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    assert_eq!(joined.parts.len(), 1);
    part(
        store,
        &joined.parts[0].sha256,
        joined.parts[0].generation.get(),
    )
    .await
}

#[tokio::test]
async fn sto_8_2_con_58_3_con_58_4_each_attempted_record_carries_its_delivered_outcome() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let folder = Some("01938f2a-0000-7000-8000-0000000000f1");
    let done = recorder
        .attempted(&act_of(RecordedAct::CreateFolder, folder))
        .await
        .unwrap();
    ports.clock.advance(Duration::from_secs(1));
    recorder
        .attempted(&act_of(RecordedAct::RenameFolder, folder))
        .await
        .unwrap();
    item_step(&store, &ports, "folders", done.as_str()).await;
    recorder.close().await.unwrap();
    let written = records(&store).await;
    let day = only_part(&store).await;
    let delivered_of = |record_id: &str| {
        day.records
            .iter()
            .find(|item| id_of(&item.record) == record_id)
            .map(|item| (item.record.outcome, item.delivered))
            .unwrap()
    };
    assert_eq!(delivered_of(&id_of(&written[0])).1, None);
    assert_eq!(
        delivered_of(&id_of(&written[1])),
        (
            ActivityRecordOutcome::Attempted,
            Some(ActivityDayRecordsItemDelivered::Done)
        )
    );
    assert_eq!(
        delivered_of(&id_of(&written[2])),
        (
            ActivityRecordOutcome::Attempted,
            Some(ActivityDayRecordsItemDelivered::NotDone)
        )
    );
    assert_eq!(delivered_of(&id_of(&written[3])).1, None);
    assert_eq!(day.records.len(), 4);
}

#[tokio::test]
async fn con_57_1_a_day_with_an_open_chain_is_not_joined() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    writer.write(sign_ins(2)).await;
    let steps = steps_of(&ports, &store, OTHER_SERVER);
    let failure = join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
}

/// Writes, as another server, a joined day of 2026-06-30 that holds `day`, `count` and no part,
/// then reads the log: the code of its failure, if any.
async fn read_with_joined(day: &str, count: i64) -> Option<&'static str> {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let mut writer = ChainWriter::new(ports.steps(&store));
    assert_eq!(writer.write(sign_ins(3)).await.written, 3);
    writer.close().await.unwrap();
    let joined = ActivityJoinedDocument {
        contract: ActivityJoinedContract::CeyxActivityJoined,
        contract_version: "1.0.0".to_owned(),
        count: SafeInteger::new(count).unwrap(),
        day: Date::parse(day).unwrap(),
        parts: Vec::new(),
    };
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: "ceyx.activity_joined".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: write_activity_joined(&joined),
        }),
        record_id: None,
        claim: None,
    };
    let closer = Ports::new(2);
    let sequence = SequenceName::new("activity/2026-06-30/joined").unwrap();
    closer
        .steps(&store)
        .write(&sequence, None, step)
        .await
        .unwrap();
    read_page(&store, &Filters::default(), 10)
        .await
        .err()
        .map(|failure| failure.code_text())
}

#[tokio::test]
async fn con_57_3_a_joined_day_of_another_day_or_with_too_few_parts_is_damaged() {
    assert_eq!(read_with_joined("2026-06-30", 0).await, None);
    assert_eq!(
        read_with_joined("2026-06-29", 0).await,
        Some("CYX_STO_CORRUPT")
    );
    assert_eq!(
        read_with_joined("2026-06-30", 5).await,
        Some("CYX_STO_CORRUPT")
    );
}
