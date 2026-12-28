//! Damaged snapshots and parts (CON-54.2, CON-55.3).

use ceyx_contracts::document::{
    AccipiterNumber, AccipiterValue, Node, SafeInteger, canonical_bytes,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    SnapshotContentName, SnapshotContract, SnapshotDocument, SnapshotFeedsItem,
    SnapshotPartContract, SnapshotPartDocument, SnapshotPartSequencesItem,
    SnapshotPartSequencesItemBody, SnapshotPartsItem, SnapshotUnsettledItem, Uuid, write_snapshot,
    write_snapshot_part,
};
use ceyx_storage::sequence::{ContentName, write_content};

use super::super::{Bucket, IndexContent, read_snapshot_content};
use super::SESSION;
use crate::library::tests::{MemoryStore, entry, entry_body, grants_body, has_code, name};
use crate::library::{IndexedState, LibraryIndex, TextNameForm};

/// A sequence of a part: `sequence` at step 2, with a body or without.
fn sequence(sequence: &str, with_body: bool) -> SnapshotPartSequencesItem {
    let body = grants_body();
    SnapshotPartSequencesItem {
        body: with_body.then_some(SnapshotPartSequencesItemBody {
            contract: body.contract,
            contract_version: body.contract_version,
            as_read: body.as_read,
        }),
        number: SafeInteger::new(2).unwrap(),
        sequence: sequence.to_owned(),
    }
}

/// `name` as a snapshot writes it.
fn written(name: &ContentName) -> SnapshotContentName {
    SnapshotContentName {
        generation: SafeInteger::new(0).unwrap(),
        sha256: super::digits_of(name),
    }
}

/// Writes a part of `bucket` holding `sequences`, and a snapshot that names it as the part of
/// `given`, and reads the snapshot.
async fn read_with_part(
    bucket: u16,
    given: u16,
    sequences: Vec<SnapshotPartSequencesItem>,
) -> Result<(), Failure> {
    content_with_part(bucket, given, sequences)
        .await
        .map(|_| ())
}

/// As [`read_with_part`]: what the snapshot holds.
async fn content_with_part(
    bucket: u16,
    given: u16,
    sequences: Vec<SnapshotPartSequencesItem>,
) -> Result<IndexContent, Failure> {
    let store = MemoryStore::default();
    let part = SnapshotPartDocument {
        bucket: SafeInteger::new(i64::from(bucket)).unwrap(),
        contract: SnapshotPartContract::CeyxSnapshotPart,
        contract_version: "1.0.0".to_owned(),
        sequences,
    };
    let part = write_content(&store, canonical_bytes(&write_snapshot_part(&part)), 0)
        .await
        .unwrap();
    let snapshot = SnapshotDocument {
        contract: SnapshotContract::CeyxSnapshot,
        contract_version: "1.0.0".to_owned(),
        feeds: Vec::new(),
        parts: vec![SnapshotPartsItem {
            bucket: SafeInteger::new(i64::from(given)).unwrap(),
            content: written(&part),
        }],
        registry: SafeInteger::new(1).unwrap(),
        unsettled: Vec::new(),
    };
    let snapshot = write_content(&store, canonical_bytes(&write_snapshot(&snapshot)), 0)
        .await
        .unwrap();
    read_snapshot_content(&store, &snapshot).await
}

/// The bucket of `sequence`.
fn bucket(sequence: &str) -> u16 {
    Bucket::of(&name(sequence)).get()
}

#[tokio::test]
async fn con_55_3_a_body_against_the_sealing_of_its_sequence_is_damaged() {
    let entries = "entries/d_sales_overview";

    let sealed_with_body = read_with_part(
        bucket(SESSION),
        bucket(SESSION),
        vec![sequence(SESSION, true)],
    )
    .await;
    let open_without_body = read_with_part(
        bucket(entries),
        bucket(entries),
        vec![sequence(entries, false)],
    )
    .await;
    let both_right = read_with_part(
        bucket(SESSION),
        bucket(SESSION),
        vec![sequence(SESSION, false)],
    )
    .await;

    assert!(has_code(&sealed_with_body.unwrap_err(), "CYX_STO_CORRUPT"));
    assert!(has_code(&open_without_body.unwrap_err(), "CYX_STO_CORRUPT"));
    assert!(both_right.is_ok());
}

#[tokio::test]
async fn con_55_3_a_part_of_another_bucket_or_out_of_order_is_damaged() {
    let entries = "entries/d_sales_overview";
    let other = (bucket(entries) + 1) % 4_096;

    let given_another = read_with_part(bucket(entries), other, vec![sequence(entries, true)]).await;
    let holding_another = read_with_part(other, other, vec![sequence(entries, true)]).await;
    let repeated = read_with_part(
        bucket(entries),
        bucket(entries),
        vec![sequence(entries, true), sequence(entries, true)],
    )
    .await;

    for read in [given_another, holding_another, repeated] {
        assert!(has_code(&read.unwrap_err(), "CYX_STO_CORRUPT"));
    }
}

#[tokio::test]
async fn con_54_4_a_snapshot_that_is_absent_is_damaged() {
    let store = MemoryStore::default();
    let absent = ContentName::new([7; 32], 0).unwrap();

    let read = read_snapshot_content(&store, &absent).await;

    assert!(has_code(&read.unwrap_err(), "CYX_STO_CORRUPT"));
}

/// Writes in `store` the part of the bucket of `entries`, holding it, and answers how a
/// snapshot names it.
async fn part_of(store: &MemoryStore, entries: &str) -> SnapshotPartsItem {
    let part = SnapshotPartDocument {
        bucket: SafeInteger::new(i64::from(bucket(entries))).unwrap(),
        contract: SnapshotPartContract::CeyxSnapshotPart,
        contract_version: "1.0.0".to_owned(),
        sequences: vec![sequence(entries, true)],
    };
    let part = write_content(store, canonical_bytes(&write_snapshot_part(&part)), 0)
        .await
        .unwrap();
    SnapshotPartsItem {
        bucket: SafeInteger::new(i64::from(bucket(entries))).unwrap(),
        content: written(&part),
    }
}

#[tokio::test]
async fn con_54_2_lists_out_of_order_or_repeated_are_damaged() {
    let entries = "entries/d_sales_overview";
    let store = MemoryStore::default();
    let named = part_of(&store, entries).await;
    let feed = |server: &str| SnapshotFeedsItem {
        number: SafeInteger::new(1).unwrap(),
        server: Uuid::parse(server).unwrap(),
    };
    let unsettled = |number: i64| SnapshotUnsettledItem {
        number: SafeInteger::new(number).unwrap(),
        sequence: entries.to_owned(),
    };
    let base = SnapshotDocument {
        contract: SnapshotContract::CeyxSnapshot,
        contract_version: "1.0.0".to_owned(),
        feeds: Vec::new(),
        parts: vec![named.clone()],
        registry: SafeInteger::new(1).unwrap(),
        unsettled: Vec::new(),
    };
    let damaged = [
        SnapshotDocument {
            parts: vec![named.clone(), named],
            ..base.clone()
        },
        SnapshotDocument {
            feeds: vec![
                feed("01938f2a-0000-7000-8000-000000000002"),
                feed("01938f2a-0000-7000-8000-000000000001"),
            ],
            ..base.clone()
        },
        SnapshotDocument {
            unsettled: vec![unsettled(2), unsettled(2)],
            ..base.clone()
        },
    ];

    let whole = write_content(&store, canonical_bytes(&write_snapshot(&base)), 0)
        .await
        .unwrap();
    assert!(read_snapshot_content(&store, &whole).await.is_ok());
    for document in damaged {
        let name = write_content(&store, canonical_bytes(&write_snapshot(&document)), 0)
            .await
            .unwrap();
        let read = read_snapshot_content(&store, &name).await;
        assert!(has_code(&read.unwrap_err(), "CYX_STO_CORRUPT"));
    }
}

/// A server that starts from a snapshot whose part holds the entry of the tests, its body changed
/// by `change`: read, then held.
async fn start_with(change: impl FnOnce(&mut Vec<(String, Node)>)) -> Result<(), Failure> {
    let entries = "entries/d_sales_overview";
    let mut body = entry_body(&entry("d_sales_overview", "Sales", "f_sales", &["Revenue"]));
    let Node::Object(properties) = &mut body.as_read else {
        panic!("a state is an object");
    };
    change(properties);
    let named = |name: &str| {
        let found = properties.iter().find(|(property, _)| property == name);
        match found {
            Some((_, Node::Text(text))) => text.clone(),
            _ => panic!("the body has an envelope"),
        }
    };
    let mut held = sequence(entries, true);
    held.body = Some(SnapshotPartSequencesItemBody {
        contract: named("contract"),
        contract_version: named("contract_version"),
        as_read: body.as_read,
    });
    let content = content_with_part(bucket(entries), bucket(entries), vec![held]).await?;
    let states = content.sequences.into_iter().map(|held| {
        let (number, body) = (held.number, held.body.unwrap());
        (held.sequence, IndexedState { number, body })
    });
    let (store, forms) = (MemoryStore::default(), TextNameForm::new().unwrap());
    LibraryIndex::new()
        .load(&store, &forms, states.collect())
        .await
}

/// Gives the property `name` of `properties` the value `value`.
fn set(properties: &mut Vec<(String, Node)>, name: &str, value: Node) {
    properties.retain(|(property, _)| property != name);
    properties.push((name.to_owned(), value));
}

/// Whether a server that starts with the body of an entry changed by `change` finds it damaged.
async fn is_damaged(change: impl FnOnce(&mut Vec<(String, Node)>)) -> bool {
    match start_with(change).await {
        Ok(()) => false,
        Err(failure) => has_code(&failure, "CYX_STO_CORRUPT"),
    }
}

/// `text` as a value of a body.
fn text(text: &str) -> Node {
    Node::Text(text.to_owned())
}

#[tokio::test]
async fn sto_12_7_con_37_3_a_damaged_body_of_an_entry_is_refused_at_the_start() {
    assert!(start_with(|_| ()).await.is_ok());
    assert!(is_damaged(|body| set(body, "foo", text("bar"))).await);
    assert!(is_damaged(|body| body.retain(|(name, _)| name != "name")).await);
    assert!(is_damaged(|body| set(body, "name", Node::Boolean(true))).await);
    assert!(is_damaged(|body| set(body, "name", text("Sale\u{301}s"))).await);
}

#[tokio::test]
async fn sto_12_7_con_37_3_a_body_of_another_contract_or_version_is_refused_at_the_start() {
    assert!(is_damaged(|body| set(body, "contract", text("ceyx.grants"))).await);
    assert!(is_damaged(|body| set(body, "contract", text("ceyx.unknown"))).await);
    assert!(is_damaged(|body| set(body, "contract_version", text("9.0.0"))).await);
    let grants = |body: &mut Vec<_>| {
        let Node::Object(properties) = grants_body().as_read else {
            panic!("grants are an object");
        };
        *body = properties;
    };
    assert!(is_damaged(grants).await);
}

#[tokio::test]
async fn sto_12_7_con_1_27_a_body_with_a_value_of_accipiter_is_refused_at_the_start() {
    let half = AccipiterNumber::new(12.5).unwrap();
    for value in [AccipiterValue::Null, AccipiterValue::Number(half)] {
        assert!(is_damaged(|body| set(body, "description", Node::Value(value))).await);
    }
}
