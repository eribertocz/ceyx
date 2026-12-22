//! Writing a snapshot (STO-5.5, CON-54, CON-55): its parts, then the snapshot that names them.
//! The turn that takes it, and its step of `work/snapshots`, are Maintenance's (CON-53.3).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ceyx_contracts::document::{ContractName, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    SnapshotContentName, SnapshotContract, SnapshotDocument, SnapshotFeedsItem,
    SnapshotPartContract, SnapshotPartDocument, SnapshotPartSequencesItem,
    SnapshotPartSequencesItemBody, SnapshotPartsItem, SnapshotUnsettledItem, write_snapshot,
    write_snapshot_part,
};
use ceyx_storage::removal::{CondemnedContent, save_content};
use ceyx_storage::sequence::ContentName;
use ceyx_storage::store::ObjectStore;

use super::bucket::Bucket;
use super::content::{
    FeedPosition, IndexContent, LARGEST_POSITION, Positions, SnapshotSequence, is_sealed,
};
use super::limits::{PART_LIMITS, SNAPSHOT_LIMITS, fits};
use crate::library::BODY_VERSION;

/// The most feeds of a snapshot (CON-54.2).
const MOST_FEEDS: usize = 1_000;

/// The most announcements not settled of a snapshot (CON-54.2).
const MOST_UNSETTLED: usize = 10_000;

/// The most sequences of a part (CON-55.2, CON-55.4).
const MOST_SEQUENCES: usize = 1_000;

/// The feeds and the announcements of a snapshot, as it writes them.
type PositionLists = (Vec<SnapshotFeedsItem>, Vec<SnapshotUnsettledItem>);

/// The bucket of a part and its canonical bytes.
type PartBytes = (Bucket, Vec<u8>);

/// What writing a snapshot gave (CON-54.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotTaken {
    /// The snapshot was written: the content name a step of `work/snapshots` gives it.
    Written(ContentName),
    /// The snapshot would pass a limit of CON-54.5 or CON-55.4: it is not taken, and the next
    /// turn tries again (CON-54.4).
    NotTaken,
}

/// Writes `content` as a snapshot: each part, then the `ceyx.snapshot` that names them, as
/// content under a name that is not condemned (STO-9.6). The same index gives the same bytes on
/// every platform, so a snapshot of an index that has not changed names the same parts
/// (CON-54.1, ENG-4.1). Parts written before a limit is found are named by no step and go with
/// the cleaning (STO-3.4).
///
/// # Errors
///
/// [`Failure::internal`] when a sequence is held twice, or its body is present or absent against
/// its sealing (CON-55.3): a defect of the caller. The failures of `condemned` and of storage.
pub async fn take_snapshot(
    store: &dyn ObjectStore,
    condemned: &dyn CondemnedContent,
    content: &IndexContent,
) -> Result<SnapshotTaken, Failure> {
    let Some((feeds, unsettled)) = positions_of(&content.positions)? else {
        return Ok(SnapshotTaken::NotTaken);
    };
    let Some(parts) = parts_of(&content.sequences)? else {
        return Ok(SnapshotTaken::NotTaken);
    };
    let mut named = Vec::with_capacity(parts.len());
    for (bucket, bytes) in parts {
        let name = save_content(store, bytes, condemned).await?;
        named.push(SnapshotPartsItem {
            bucket: integer(u64::from(bucket.get()))?,
            content: written_name(&name)?,
        });
    }
    let document = SnapshotDocument {
        contract: SnapshotContract::CeyxSnapshot,
        contract_version: BODY_VERSION.to_owned(),
        feeds,
        parts: named,
        registry: position(content.positions.registry)?,
        unsettled,
    };
    let bytes = canonical_bytes(&write_snapshot(&document));
    if !fits(&bytes, ContractName::Snapshot, SNAPSHOT_LIMITS) {
        return Ok(SnapshotTaken::NotTaken);
    }
    Ok(SnapshotTaken::Written(
        save_content(store, bytes, condemned).await?,
    ))
}

/// The feeds and the announcements of `positions`, in the order of CON-54.2, or `None` when
/// they pass its limits.
///
/// # Errors
///
/// [`Failure::internal`] when a position is above 999 999 999 999.
fn positions_of(positions: &Positions) -> Result<Option<PositionLists>, Failure> {
    if positions.feeds.len() > MOST_FEEDS || positions.unsettled.len() > MOST_UNSETTLED {
        return Ok(None);
    }
    let mut feeds: Vec<&FeedPosition> = positions.feeds.iter().collect();
    feeds.sort_by(|left, right| left.server.as_str().cmp(right.server.as_str()));
    let feeds = feeds
        .into_iter()
        .map(|feed| {
            Ok(SnapshotFeedsItem {
                number: position(feed.number)?,
                server: feed.server.clone(),
            })
        })
        .collect::<Result<_, Failure>>()?;
    let unsettled: BTreeSet<(&str, u64)> = positions
        .unsettled
        .iter()
        .map(|place| (place.sequence.as_str(), place.number.get()))
        .collect();
    let unsettled = unsettled
        .into_iter()
        .map(|(sequence, number)| {
            Ok(SnapshotUnsettledItem {
                number: position(number)?,
                sequence: sequence.to_owned(),
            })
        })
        .collect::<Result<_, Failure>>()?;
    Ok(Some((feeds, unsettled)))
}

/// The canonical bytes of the part of each bucket that holds a sequence, in increasing order of
/// bucket, or `None` when a part would pass a limit of CON-55.4.
///
/// # Errors
///
/// [`Failure::internal`] when a sequence is held twice or its body is against its sealing.
fn parts_of(sequences: &[SnapshotSequence]) -> Result<Option<Vec<PartBytes>>, Failure> {
    let mut buckets: BTreeMap<Bucket, BTreeMap<&str, &SnapshotSequence>> = BTreeMap::new();
    for sequence in sequences {
        if sequence.body.is_some() == is_sealed(&sequence.sequence) {
            return Err(Failure::internal());
        }
        let bucket = buckets.entry(Bucket::of(&sequence.sequence)).or_default();
        if bucket
            .insert(sequence.sequence.as_str(), sequence)
            .is_some()
        {
            return Err(Failure::internal());
        }
    }
    let mut parts = Vec::with_capacity(buckets.len());
    for (bucket, held) in buckets {
        if held.len() > MOST_SEQUENCES {
            return Ok(None);
        }
        let document = SnapshotPartDocument {
            bucket: integer(u64::from(bucket.get()))?,
            contract: SnapshotPartContract::CeyxSnapshotPart,
            contract_version: BODY_VERSION.to_owned(),
            sequences: held
                .into_values()
                .map(part_sequence)
                .collect::<Result<_, _>>()?,
        };
        let bytes = canonical_bytes(&write_snapshot_part(&document));
        if !fits(&bytes, ContractName::SnapshotPart, PART_LIMITS) {
            return Ok(None);
        }
        parts.push((bucket, bytes));
    }
    Ok(Some(parts))
}

/// `sequence` as a part holds it (CON-55.3).
fn part_sequence(sequence: &SnapshotSequence) -> Result<SnapshotPartSequencesItem, Failure> {
    Ok(SnapshotPartSequencesItem {
        body: sequence
            .body
            .as_ref()
            .map(|body| {
                body.step_body().map(|body| SnapshotPartSequencesItemBody {
                    contract: body.contract,
                    contract_version: body.contract_version,
                    as_read: body.as_read,
                })
            })
            .transpose()?,
        number: position(sequence.number.get())?,
        sequence: sequence.sequence.as_str().to_owned(),
    })
}

/// `name` as a snapshot writes it (CON-54.2).
fn written_name(name: &ContentName) -> Result<SnapshotContentName, Failure> {
    let mut sha256 = String::with_capacity(64);
    for byte in name.digest() {
        // Writing to a `String` cannot fail.
        let _ = write!(sha256, "{byte:02x}");
    }
    Ok(SnapshotContentName {
        generation: integer(u64::from(name.generation()))?,
        sha256,
    })
}

/// The position `number`, at most 999 999 999 999.
///
/// # Errors
///
/// [`Failure::internal`] above it.
fn position(number: u64) -> Result<SafeInteger, Failure> {
    if number > LARGEST_POSITION {
        return Err(Failure::internal());
    }
    integer(number)
}

/// `number` as an integer of a document.
///
/// # Errors
///
/// [`Failure::internal`] when it is not a safe integer.
fn integer(number: u64) -> Result<SafeInteger, Failure> {
    i64::try_from(number)
        .ok()
        .and_then(SafeInteger::new)
        .ok_or_else(Failure::internal)
}
