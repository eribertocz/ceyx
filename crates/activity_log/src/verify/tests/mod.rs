//! The tests of the verification (CON-15.3, CON-15.11 to CON-15.13), on a store in memory.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::generated::{
    ActivityGroupContract, ActivityGroupDocument, StepBody, write_activity_group,
};
use ceyx_crypto::SigningKey;
use ceyx_storage::sequence::{NewStep, StepHolding, StepNumber};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore};

use crate::chain::tests::{MemoryStore, Ports, chain_of, groups_of, step_name};
use crate::day::tests::{NothingCondemned, OTHER_SERVER, key, keys, steps_of};
use crate::day::{close_day, close_open_chains, join_day};
use crate::record::tests::{act_of, recorder};
use crate::record::{Ended, RecordedAct};
use crate::verify::{Finding, FindingKind, RecordsKept, ensure_whole, verify_days};

/// The day of the tests.
const DAY: &str = "2026-06-30";

/// Records kept for 30 days, `days` days after 2026-06-30T12:00:00Z.
pub(crate) fn kept(days: i128) -> RecordsKept {
    RecordsKept {
        days: 30,
        now: WallTime::from_unix_nanoseconds(1_782_820_800_000_000_000 + days * 86_400_000_000_000),
    }
}

/// Server 1 records `count` sign-ins on 2026-06-30 and closes its chain; another server closes
/// the day with `key`.
async fn closed_day(store: &MemoryStore, count: usize, key: &SigningKey) {
    let ports = Ports::new(1);
    let writer = recorder(&ports, store);
    for _ in 0..count {
        writer
            .ended(&act_of(RecordedAct::SignIn, None), Ended::Done)
            .await
            .unwrap();
    }
    writer.close().await.unwrap();
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, store, OTHER_SERVER);
    let chains = close_open_chains(&steps, DAY).await.unwrap();
    join_day(&steps, DAY, &NothingCondemned).await.unwrap();
    close_day(&steps, DAY, &chains, key).await.unwrap();
}

/// The kinds of the findings of 2026-06-30.
async fn kinds(store: &MemoryStore) -> Vec<FindingKind> {
    verify_days(store, &keys(), DAY, DAY, kept(1))
        .await
        .unwrap()
        .into_iter()
        .map(|finding: Finding| finding.kind)
        .collect()
}

/// Puts `bytes` under `name`, replacing what is there.
async fn replace(store: &MemoryStore, name: &str, bytes: Vec<u8>) {
    let name = ObjectName::new(name).unwrap();
    store.delete(&name).await.unwrap();
    assert_eq!(
        store.create(&name, bytes).await.unwrap(),
        CreateOutcome::Created
    );
}

#[tokio::test]
async fn con_15_12_a_whole_day_verifies() {
    let store = MemoryStore::default();
    closed_day(&store, 3, &key()).await;
    let findings = verify_days(&store, &keys(), DAY, DAY, kept(1))
        .await
        .unwrap();
    assert_eq!(findings, []);
    assert_eq!(ensure_whole(&findings), Ok(()));
}

#[tokio::test]
async fn con_15_11_con_15_12_the_last_3_records_of_a_chain_deleted_fail_verify() {
    let store = MemoryStore::default();
    closed_day(&store, 3, &key()).await;
    for number in [3, 4, 5] {
        store
            .delete(&ObjectName::new(&step_name(DAY, number)).unwrap())
            .await
            .unwrap();
    }
    let found = kinds(&store).await;
    assert!(found.contains(&FindingKind::ChainNotClosed));
    let findings = verify_days(&store, &keys(), DAY, DAY, kept(1))
        .await
        .unwrap();
    assert_eq!(
        ensure_whole(&findings).unwrap_err().code_text(),
        "CYX_ACT_CHAIN_BROKEN"
    );
}

#[tokio::test]
async fn con_15_12_a_whole_day_of_chains_deleted_fails_on_the_missing_day() {
    let store = MemoryStore::default();
    closed_day(&store, 1, &key()).await;
    for name in store.names() {
        if name.starts_with("activity/") {
            store
                .delete(&ObjectName::new(&name).unwrap())
                .await
                .unwrap();
        }
    }
    let findings = verify_days(&store, &keys(), DAY, "2026-07-01", kept(1))
        .await
        .unwrap();
    let kinds: Vec<_> = findings
        .iter()
        .map(|finding| (finding.day.as_str(), finding.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (DAY, FindingKind::MissingDay),
            ("2026-07-01", FindingKind::MissingDay)
        ]
    );
}

#[tokio::test]
async fn con_15_3_con_67_6_one_record_altered_fails_verify_on_previous_naming_that_record() {
    let store = MemoryStore::default();
    closed_day(&store, 3, &key()).await;
    let mut records = groups_of(&store, DAY).await[1].clone();
    let altered = records[0].record_id.clone();
    records[0].request_id =
        ceyx_contracts::generated::Uuid::parse("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a99").unwrap();
    let body = StepBody {
        contract: "ceyx.activity_group".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: write_activity_group(&ActivityGroupDocument {
            contract: ActivityGroupContract::CeyxActivityGroup,
            contract_version: "1.0.0".to_owned(),
            records,
        }),
    };
    let chain = chain_of(DAY);
    let ports = Ports::new(4);
    let name = step_name(DAY, 2);
    store
        .delete(&ObjectName::new(&name).unwrap())
        .await
        .unwrap();
    let before = match ceyx_storage::sequence::read_step(&store, &chain, StepNumber::FIRST)
        .await
        .unwrap()
    {
        ceyx_storage::sequence::StepRead::Found(step) => step,
        ceyx_storage::sequence::StepRead::Absent => panic!("no step"),
    };
    let step = NewStep {
        holding: StepHolding::Change(body),
        record_id: None,
        claim: None,
    };
    ports
        .steps(&store)
        .write(&chain, Some(&before), step)
        .await
        .unwrap();
    let findings = verify_days(&store, &keys(), DAY, DAY, kept(1))
        .await
        .unwrap();
    let broken = findings
        .iter()
        .find(|finding| finding.kind == FindingKind::BrokenPrevious)
        .unwrap();
    assert_eq!(broken.record_id, Some(altered));
}

#[tokio::test]
async fn con_15_13_chains_and_digest_replaced_without_the_signing_key_fail_on_the_signature() {
    let store = MemoryStore::default();
    closed_day(&store, 2, &key()).await;
    let forged = MemoryStore::default();
    let p256 = "308187020100301306072a8648ce3d020106082a8648ce3d030107046d306b0201010420b853f17e4a7d08763c17e086efb71e00f2707818592789503e57ffa7bdca6826a144034200048e8a90ed164562b61601c6cd09045bb2e16e995d2469abab3ae090d0e822aa0bffd9d267ccf4d86cf6fe13390479aab5a75503fda57a24f275bb0c3f45c80946";
    let bytes: Vec<u8> = (0..p256.len())
        .step_by(2)
        .map(|place| u8::from_str_radix(&p256[place..place + 2], 16).unwrap())
        .collect();
    closed_day(&forged, 5, &SigningKey::from_pkcs8(&bytes).unwrap()).await;
    for name in store.names() {
        store
            .delete(&ObjectName::new(&name).unwrap())
            .await
            .unwrap();
    }
    for name in forged.names() {
        let object = ObjectName::new(&name).unwrap();
        let ceyx_storage::store::ReadOutcome::Found(bytes) =
            forged.read(&object, 50_000_000).await.unwrap()
        else {
            panic!("no object");
        };
        replace(&store, &name, bytes).await;
    }
    assert_eq!(kinds(&store).await, [FindingKind::SignatureInvalid]);
}

#[tokio::test]
async fn con_15_12_a_day_past_its_keeping_time_is_verified_by_its_digest_alone() {
    assert_eq!(kept(0).first_day().unwrap(), "2026-05-31");
    let store = MemoryStore::default();
    closed_day(&store, 3, &key()).await;
    store
        .delete(&ObjectName::new(&step_name(DAY, 2)).unwrap())
        .await
        .unwrap();
    let published = keys();
    let findings = |days| verify_days(&store, &published, DAY, DAY, kept(days));
    assert_eq!(
        findings(30).await.unwrap()[0].kind,
        FindingKind::ChainNotClosed
    );
    assert_eq!(findings(31).await.unwrap(), []);
    let digest = ObjectName::new("activity/digests/000000000/000000000001").unwrap();
    store.delete(&digest).await.unwrap();
    assert_eq!(findings(31).await.unwrap()[0].kind, FindingKind::MissingDay);
}
