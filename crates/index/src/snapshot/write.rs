//! Writing a snapshot (STO-5.5, CON-54, CON-55): its parts, then the snapshot that names them.
//! The turn that takes it, and its step of `work/snapshots`, are Maintenance's (CON-53.3).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ceyx_contracts::document::{ContractName, Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    SnapshotContentName, SnapshotContract, SnapshotDocument, SnapshotFeedsItem,
    SnapshotPartContract, SnapshotPartDocument, SnapshotPartSequencesItem,
    SnapshotPartSequencesItemBody, SnapshotPartsItem, SnapshotUnsettledItem, write_snapshot,
    write_snapshot_part,
};
use ceyx_storage::removal::{CondemnedContent, save_content};
use ceyx_storage::sequence::{ContentName, SequenceName};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{ReadFuture, Several};
use tokio::sync::Semaphore;

use super::bucket::Bucket;
use super::content::{FeedPosition, LARGEST_POSITION, Positions, SnapshotSequence, is_sealed};
use super::limits::{Limits, PART_LIMITS, SNAPSHOT_LIMITS, fits};
use super::source::SnapshotSource;
use crate::library::{BODY_VERSION, aside};

/// The most feeds of a snapshot (CON-54.2).
const MOST_FEEDS: usize = 1_000;

/// The most announcements not settled of a snapshot (CON-54.2).
const MOST_UNSETTLED: usize = 10_000;

/// The most sequences of a part (CON-55.2, CON-55.4).
const MOST_SEQUENCES: usize = 1_000;

/// The feeds and the announcements of a snapshot, as it writes them.
type PositionLists = (Vec<SnapshotFeedsItem>, Vec<SnapshotUnsettledItem>);

/// The parts in memory at once: built, or being written.
pub const PARTS_AT_ONCE: usize = 8;

/// The names of sequences read out at once, for which the index is held.
pub(super) const NAMES_AT_ONCE: usize = 1_000;

/// What writing a snapshot gave (CON-54.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotTaken {
    /// The snapshot was written: the content name a step of `work/snapshots` gives it.
    Written(ContentName),
    /// The snapshot would pass a limit of CON-54.5 or CON-55.4: it is not taken, and the next
    /// turn tries again (CON-54.4).
    NotTaken,
}

/// Writes the index `source` gives as a snapshot: each part, then the `ceyx.snapshot` that names
/// them, as content under a name that is not condemned (STO-9.6). The same index gives the same
/// bytes on every platform, so a snapshot of an index that has not changed names the same parts
/// (CON-54.1, ENG-4.1). Parts written before a limit is found are named by no step and go with
/// the cleaning (STO-3.4).
///
/// At any size it leaves the workers to the rounds and to whoever asks (STO-5.5): the index is
/// read out a page at a time, each part is built and read back on a thread for blocking work, one
/// after another, and no more than [`PARTS_AT_ONCE`] parts are in memory while they are written.
///
/// # Errors
///
/// [`Failure::internal`] when a sequence is held twice, or its body is present or absent against
/// its sealing (CON-55.3): a defect of the caller. The failures of `condemned` and of storage.
pub async fn take_snapshot(
    store: &dyn ObjectStore,
    condemned: &dyn CondemnedContent,
    source: &dyn SnapshotSource,
) -> Result<SnapshotTaken, Failure> {
    let positions = source.positions();
    let registry = position(positions.registry)?;
    let Some((feeds, unsettled)) = positions_of(positions)? else {
        return Ok(SnapshotTaken::NotTaken);
    };
    let buckets = buckets_of(source).await?;
    if buckets.values().any(|names| names.len() > MOST_SEQUENCES) {
        return Ok(SnapshotTaken::NotTaken);
    }
    let parts = PartWriter {
        store,
        condemned,
        source,
        building: Semaphore::new(1),
    };
    let Some(parts) = parts.write_all(&buckets).await? else {
        return Ok(SnapshotTaken::NotTaken);
    };
    let document = SnapshotDocument {
        contract: SnapshotContract::CeyxSnapshot,
        contract_version: BODY_VERSION.to_owned(),
        feeds,
        parts,
        registry,
        unsettled,
    };
    let bytes = aside(move || {
        Ok(built(
            &write_snapshot(&document),
            ContractName::Snapshot,
            SNAPSHOT_LIMITS,
        ))
    })
    .await?;
    let Some(bytes) = bytes else {
        return Ok(SnapshotTaken::NotTaken);
    };
    Ok(SnapshotTaken::Written(
        save_content(store, bytes, condemned).await?,
    ))
}

/// The names of the sequences of `source`, by bucket, each in increasing byte order.
///
/// # Errors
///
/// [`Failure::internal`] when a sequence is held twice; the failures of `source`.
async fn buckets_of(
    source: &dyn SnapshotSource,
) -> Result<BTreeMap<Bucket, Vec<SequenceName>>, Failure> {
    let mut buckets: BTreeMap<Bucket, Vec<SequenceName>> = BTreeMap::new();
    let mut last: Option<SequenceName> = None;
    loop {
        let names = source.names_after(last.as_ref(), NAMES_AT_ONCE)?;
        if names.is_empty() {
            return Ok(buckets);
        }
        for name in names {
            if last.as_ref().is_some_and(|last| *last >= name) {
                return Err(Failure::internal());
            }
            last = Some(name.clone());
            buckets.entry(Bucket::of(&name)).or_default().push(name);
        }
        tokio::task::yield_now().await;
    }
}

/// What writing the part of a bucket gave.
enum PartWritten {
    /// It is written, and the snapshot names it so.
    Named(SnapshotPartsItem),
    /// The index no longer holds a sequence of the bucket: it has no part.
    Empty,
    /// It would pass a limit of CON-55.4.
    PastLimit,
}

/// What writes the parts of one snapshot.
struct PartWriter<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The condemned content.
    condemned: &'a dyn CondemnedContent,
    /// What the snapshot is taken of.
    source: &'a dyn SnapshotSource,
    /// Held by the part that is built: one at a time, so that a snapshot takes one processor of
    /// the server at most.
    building: Semaphore,
}

impl PartWriter<'_> {
    /// Writes the part of each of `buckets`, and gives what the snapshot names them, in increasing
    /// order of bucket; `None` when one would pass a limit.
    ///
    /// # Errors
    ///
    /// As [`PartWriter::write`].
    async fn write_all(
        &self,
        buckets: &BTreeMap<Bucket, Vec<SequenceName>>,
    ) -> Result<Option<Vec<SnapshotPartsItem>>, Failure> {
        let parts = buckets
            .iter()
            .map(|(bucket, names)| -> ReadFuture<'_, _> { Box::pin(self.write(*bucket, names)) });
        let mut parts = Several::at_most(PARTS_AT_ONCE, parts);
        let mut named = Vec::with_capacity(buckets.len());
        while let Some(part) = parts.next().await {
            match part? {
                PartWritten::Named(part) => named.push(part),
                PartWritten::Empty => {}
                PartWritten::PastLimit => return Ok(None),
            }
        }
        Ok(Some(named))
    }

    /// Builds the part of `bucket`, the sequences `names`, reads it back and writes it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the body of a sequence is against its sealing; the failures of
    /// the source, of the condemned content and of storage.
    async fn write(&self, bucket: Bucket, names: &[SequenceName]) -> Result<PartWritten, Failure> {
        let building = self.building.acquire().await;
        let building = building.map_err(|_| Failure::internal())?;
        let mut held = Vec::with_capacity(names.len());
        for name in names {
            held.extend(self.source.sequence(name)?);
        }
        if held.is_empty() {
            return Ok(PartWritten::Empty);
        }
        let bytes = aside(move || part_bytes(bucket, &held)).await?;
        drop(building);
        let Some(bytes) = bytes else {
            return Ok(PartWritten::PastLimit);
        };
        let name = save_content(self.store, bytes, self.condemned).await?;
        Ok(PartWritten::Named(SnapshotPartsItem {
            bucket: integer(u64::from(bucket.get()))?,
            content: written_name(&name)?,
        }))
    }
}

/// The canonical bytes of the part of `bucket` that holds `held`, in increasing byte order of
/// name, or `None` when it would pass a limit of CON-55.4.
///
/// # Errors
///
/// [`Failure::internal`] when the body of a sequence is against its sealing.
fn part_bytes(bucket: Bucket, held: &[SnapshotSequence]) -> Result<Option<Vec<u8>>, Failure> {
    let document = SnapshotPartDocument {
        bucket: integer(u64::from(bucket.get()))?,
        contract: SnapshotPartContract::CeyxSnapshotPart,
        contract_version: BODY_VERSION.to_owned(),
        sequences: held
            .iter()
            .map(part_sequence)
            .collect::<Result<_, Failure>>()?,
    };
    Ok(built(
        &write_snapshot_part(&document),
        ContractName::SnapshotPart,
        PART_LIMITS,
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

/// The canonical bytes of `tree`, read back as a `contract`, or `None` when they do not read so
/// within `limits`.
fn built(tree: &Node, contract: ContractName, limits: Limits) -> Option<Vec<u8>> {
    let bytes = canonical_bytes(tree);
    fits(&bytes, contract, limits).then_some(bytes)
}

/// `sequence` as a part holds it (CON-55.3).
///
/// # Errors
///
/// [`Failure::internal`] when its body is present or absent against its sealing.
fn part_sequence(sequence: &SnapshotSequence) -> Result<SnapshotPartSequencesItem, Failure> {
    if sequence.body.is_some() == is_sealed(&sequence.sequence) {
        return Err(Failure::internal());
    }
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
