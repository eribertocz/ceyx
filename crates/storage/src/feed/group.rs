//! Records put into the objects of a feed, in groups (STO-5.14, CON-39.1).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::FeedRecordsRecord;

use super::body::feed_tree;
use super::record::{FeedRecord, record_entry};

/// The most records of one feed object (STO-5.14).
const MOST_RECORDS: usize = 1_000;

/// The most canonical bytes of the body of one feed object: 1 MiB (STO-5.14).
const MOST_BODY_BYTES: usize = 1_048_576;

/// `records`, in order, put into groups: a group takes records while it holds at most 1 000
/// and the canonical bytes of its body are at most 1 048 576 (STO-5.14).
///
/// The canonical bytes of a body are those of the body without records, then the canonical
/// bytes of each record, separated by commas (CON-1.5): a group's size is counted, not
/// written again for each record.
///
/// # Errors
///
/// [`Failure::internal`] when a record alone would make a body over 1 MiB, which the types of
/// its fields exclude.
pub(super) fn groups(records: &[FeedRecord]) -> Result<Vec<Vec<FeedRecordsRecord>>, Failure> {
    let empty = canonical_bytes(&feed_tree(&[])).len();
    let mut groups: Vec<Vec<FeedRecordsRecord>> = Vec::new();
    let mut current: Vec<FeedRecordsRecord> = Vec::new();
    let mut size = empty;
    for record in records {
        let entry = record_entry(record).ok_or_else(Failure::internal)?;
        let length = canonical_bytes(&entry.as_read).len();
        let full = current.len() == MOST_RECORDS
            || size + usize::from(!current.is_empty()) + length > MOST_BODY_BYTES;
        if full && !current.is_empty() {
            groups.push(std::mem::take(&mut current));
            size = empty;
        }
        size += usize::from(!current.is_empty()) + length;
        if size > MOST_BODY_BYTES {
            return Err(Failure::internal());
        }
        current.push(entry);
    }
    if !current.is_empty() {
        groups.push(current);
    }
    Ok(groups)
}
