//! Closing a feed whose server stopped (STO-5.9, CON-39.2).

use std::time::Duration;

use ceyx_contracts::document::{ContractName, Node};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    FeedRecordsContract, FeedRecordsDocument, FeedRecordsRecord, FeedRecordsRecordKind, StepBody,
    write_feed_records,
};
use ceyx_storage::feed::{FeedRecord, read_feed_step};
use ceyx_storage::sequence::{NewStep, StepHolding, WriteOutcome, end_of};

use super::feed::{Followed, Reading};

/// How old the last sign of life of a feed may be before this server closes it (STO-5.9,
/// STO-7.5).
pub(super) const STALE_AFTER: Duration = Duration::from_secs(90);

/// The one version of `ceyx.feed_records` this server writes (CON-39.2).
const FEED_RECORDS_VERSION: &str = "1.0.0";

/// The body of a step that closes a feed: one `ceyx.feed_records` holding only `closed`
/// (STO-5.9, CON-39.2).
pub(super) fn closed_body() -> StepBody {
    let closed = FeedRecordsRecord {
        kind: FeedRecordsRecordKind::Closed,
        as_read: Node::Object(vec![("kind".to_owned(), Node::Text("closed".to_owned()))]),
    };
    let tree = write_feed_records(&FeedRecordsDocument {
        contract: FeedRecordsContract::CeyxFeedRecords,
        contract_version: FEED_RECORDS_VERSION.to_owned(),
        records: vec![closed],
    });
    StepBody {
        contract: ContractName::FeedRecords.as_str().to_owned(),
        contract_version: FEED_RECORDS_VERSION.to_owned(),
        as_read: tree,
    }
}

/// Closes every followed feed other than this server's own, not ended, whose last sign of life
/// is more than 90 seconds old (STO-5.9): a `change` holding only `closed` after its last step
/// read, written as this server. The step written, or the step that took its number, is read
/// as any step of the feed, and the feed is read on after it.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
pub(super) async fn close_stale(
    feeds: &mut [Followed],
    reading: &mut Reading<'_, '_>,
) -> Result<(), Failure> {
    for feed in feeds {
        let stale = reading.ports.since(feed.last_sign()) > STALE_AFTER;
        if feed.identity == reading.ports.own || feed.ended || feed.finished || !stale {
            continue;
        }
        if !find_last(feed, reading).await? {
            continue;
        }
        let step = NewStep {
            holding: StepHolding::Change(closed_body()),
            record_id: None,
            claim: None,
        };
        let written = reading
            .ports
            .writer()
            .write(&feed.sequence, feed.last.as_ref(), step)
            .await;
        match written {
            Ok(WriteOutcome::Written(step) | WriteOutcome::Taken(step)) => {
                if reading.accept(feed, step) {
                    reading.read_on(feed).await?;
                }
            }
            Err(failure) => reading.damage.absorb(failure)?,
        }
    }
    Ok(())
}

/// Finds the last step of `feed`, after which it is closed, when this follower began after a
/// position and read none (STO-5.5). `false` when the feed is not to be closed now: that step is
/// damaged; it came after this round read the feed, and the next round reads it first; it ends
/// the feed, which is finished, for no step follows `leaving` or `closed` (STO-5.9); or it is
/// gone with every other, and the feed, which cleaning removed, is finished.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn find_last(feed: &mut Followed, reading: &mut Reading<'_, '_>) -> Result<bool, Failure> {
    if feed.last.is_some() || feed.position.is_none() {
        return Ok(true);
    }
    match end_of(reading.ports.store, &feed.sequence).await {
        Ok(Some(last)) if Some(last.number()) > feed.position => Ok(false),
        Ok(Some(last)) => {
            let Ok(records) = read_feed_step(&last) else {
                reading.damage.mark();
                return Ok(false);
            };
            feed.ended = records.last().is_some_and(FeedRecord::ends_the_feed);
            feed.finished = feed.ended;
            feed.last = Some(last);
            Ok(!feed.ended)
        }
        Ok(None) => {
            feed.finished = true;
            Ok(false)
        }
        Err(failure) => reading.damage.absorb(failure).map(|()| false),
    }
}
