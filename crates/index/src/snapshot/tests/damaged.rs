//! Damaged snapshots and parts (CON-54.2, CON-55.3).

use ceyx_contracts::document::{SafeInteger, canonical_bytes};
use ceyx_contracts::generated::{
    SnapshotContentName, SnapshotContract, SnapshotDocument, SnapshotFeedsItem,
    SnapshotPartContract, SnapshotPartDocument, SnapshotPartSequencesItem,
    SnapshotPartSequencesItemBody, SnapshotPartsItem, SnapshotUnsettledItem, Uuid, write_snapshot,
    write_snapshot_part,
};
use ceyx_storage::sequence::{ContentName, write_content};

use super::super::{Bucket, read_snapshot_content};
use super::SESSION;
use crate::library::tests::{MemoryStore, grants_body, has_code, name};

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
) -> Result<(), ceyx_contracts::error::Failure> {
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
    read_snapshot_content(&store, &snapshot).await.map(|_| ())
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
