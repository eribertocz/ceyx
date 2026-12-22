//! Reading a snapshot (CON-54.4, CON-55.3): the snapshot, then each part it names, checked.

use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    SnapshotDocument, SnapshotPartDocument, StepBody, Uuid, read_snapshot, read_snapshot_part,
};
use ceyx_storage::sequence::{ContentName, SequenceName, StepNumber, StepPlace, read_content};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::tree::{ReadFuture, Several};

use super::bucket::Bucket;
use super::content::{FeedPosition, IndexContent, Positions, SnapshotSequence, is_sealed};
use super::limits::{Limits, PART_LIMITS, SNAPSHOT_LIMITS};
use crate::library::{StoredBody, aside, content_name_of, corrupt, read_strict};

/// Reads the snapshot `name` and every part it names (CON-54.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the snapshot or a part is absent, does not read strictly within its
/// limits, has its lists out of order or repeated, or when a part is damaged (CON-55.3): its
/// `bucket` differs from the one the snapshot gives it or from the bucket of one of its
/// sequences, its sequences are out of order or repeated, or a `body` is present or absent
/// against the sealing of its sequence. Otherwise the failure of storage.
pub async fn read_snapshot_content(
    store: &dyn ObjectStore,
    name: &ContentName,
) -> Result<IndexContent, Failure> {
    let read = read_document(store, name, ContractName::Snapshot, SNAPSHOT_LIMITS).await?;
    let document = read_snapshot(&read).map_err(|_| corrupt())?;
    let positions = positions_of(&document)?;
    let mut parts = Vec::with_capacity(document.parts.len());
    let mut last_bucket = None;
    for part in &document.parts {
        let bucket = u16::try_from(part.bucket.get())
            .ok()
            .and_then(Bucket::new)
            .ok_or_else(corrupt)?;
        if last_bucket.is_some_and(|last| last >= bucket) {
            return Err(corrupt());
        }
        last_bucket = Some(bucket);
        let content = content_name_of(&part.content.sha256, part.content.generation.get())?;
        parts.push((bucket, content));
    }
    let reads = parts.iter().map(|(bucket, content)| -> ReadFuture<'_, _> {
        Box::pin(read_part(store, content, *bucket))
    });
    let mut reads = Several::new(reads);
    let mut sequences = Vec::new();
    while let Some(part) = reads.next().await {
        sequences.extend(part?);
    }
    Ok(IndexContent {
        positions,
        sequences,
    })
}

/// The sequences of the part `name` of `bucket`, read and checked (CON-55.3).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the part is absent or damaged; otherwise the failure of storage.
async fn read_part(
    store: &dyn ObjectStore,
    name: &ContentName,
    bucket: Bucket,
) -> Result<Vec<SnapshotSequence>, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, name, PART_LIMITS.bytes).await? else {
        return Err(corrupt());
    };
    aside(move || {
        let read = read_strict(
            &bytes,
            ContractName::SnapshotPart,
            PART_LIMITS.bytes,
            PART_LIMITS.depth,
        )?;
        let part = read_snapshot_part(&read).map_err(|_| corrupt())?;
        part_sequences(part, bucket)
    })
    .await
}

/// The document of the content `name`, read strictly as a `contract` within `limits`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is absent or does not read so; otherwise the failure of storage.
async fn read_document(
    store: &dyn ObjectStore,
    name: &ContentName,
    contract: ContractName,
    limits: Limits,
) -> Result<ceyx_contracts::document::ReadDocument, Failure> {
    let ReadOutcome::Found(bytes) = read_content(store, name, limits.bytes).await? else {
        return Err(corrupt());
    };
    read_strict(&bytes, contract, limits.bytes, limits.depth)
}

/// The positions `document` reflects (CON-54.2).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when its feeds are not in byte order of `server`, each once, or its
/// announcements not in byte order of `sequence`, then of `number`, each once.
fn positions_of(document: &SnapshotDocument) -> Result<Positions, Failure> {
    let servers: Vec<&Uuid> = document.feeds.iter().map(|feed| &feed.server).collect();
    if !servers
        .windows(2)
        .all(|pair| matches!(pair, [left, right] if left.as_str() < right.as_str()))
    {
        return Err(corrupt());
    }
    let feeds = document
        .feeds
        .iter()
        .map(|feed| {
            Ok(FeedPosition {
                server: feed.server.clone(),
                number: u64::try_from(feed.number.get()).map_err(|_| corrupt())?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    let unsettled = document
        .unsettled
        .iter()
        .map(|item| {
            let number = u64::try_from(item.number.get())
                .ok()
                .and_then(StepNumber::new);
            Ok(StepPlace {
                sequence: SequenceName::new(&item.sequence).map_err(|_| corrupt())?,
                number: number.ok_or_else(corrupt)?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    if !unsettled.windows(2).all(|pair| {
        matches!(pair, [left, right]
            if (left.sequence.as_str(), left.number) < (right.sequence.as_str(), right.number))
    }) {
        return Err(corrupt());
    }
    Ok(Positions {
        registry: u64::try_from(document.registry.get()).map_err(|_| corrupt())?,
        feeds,
        unsettled,
    })
}

/// The sequences of `part`, the part of `bucket`, checked (CON-55.3).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the part is damaged.
fn part_sequences(
    part: SnapshotPartDocument,
    bucket: Bucket,
) -> Result<Vec<SnapshotSequence>, Failure> {
    if i64::from(bucket.get()) != part.bucket.get() {
        return Err(corrupt());
    }
    let mut sequences: Vec<SnapshotSequence> = Vec::with_capacity(part.sequences.len());
    for item in part.sequences {
        let sequence = SequenceName::new(&item.sequence).map_err(|_| corrupt())?;
        let number = u64::try_from(item.number.get())
            .ok()
            .and_then(StepNumber::new)
            .ok_or_else(corrupt)?;
        let ordered = sequences
            .last()
            .is_none_or(|last| last.sequence.as_str() < sequence.as_str());
        if Bucket::of(&sequence) != bucket
            || !ordered
            || item.body.is_some() == is_sealed(&sequence)
        {
            return Err(corrupt());
        }
        let body = item
            .body
            .map(|body| {
                StoredBody::of(StepBody {
                    contract: body.contract,
                    contract_version: body.contract_version,
                    as_read: body.as_read,
                })
            })
            .transpose()?;
        sequences.push(SnapshotSequence {
            sequence,
            number,
            body,
        });
    }
    Ok(sequences)
}
