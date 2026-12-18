//! The work a server does on its own while it serves: a round of the feeds every 2 seconds
//! (STO-5.3), whose records reach the index of sessions and the event streams (SGN-4.10,
//! CON-14.12), and the issuer read again when it is due (SGN-2.2). Both stop once the server is
//! stopping (ADM-8.6). Every wait is a sleep of the clock port (ENG-4.2).

use std::time::Duration;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;
use ceyx_events::EventStreams;
use ceyx_index::follow::{FeedSink, Follower};
use ceyx_index::session::{SealedView, SessionIndex};
use ceyx_storage::feed::FeedRecord;
use ceyx_storage::sequence::StepPlace;

use super::shared::Shared;

/// How often the feeds are followed (STO-5.3).
const ROUND_EVERY: Duration = Duration::from_secs(2);

/// How often the issuer is looked at; it is read again only when none is held or its keys must
/// be refreshed (SGN-2.2).
const ISSUER_EVERY: Duration = Duration::from_secs(30);

/// The index of sessions and the event streams, as one sink of the follower.
struct Sinks<'a> {
    /// The index of sessions.
    index: &'a SessionIndex,
    /// The event streams.
    streams: &'a EventStreams,
}

impl FeedSink for Sinks<'_> {
    fn record(&self, feed: &Uuid, place: &StepPlace, records: &[FeedRecord]) {
        self.index.record(feed, place, records);
        self.streams.record(feed, place, records);
    }

    fn settled(&self, place: &StepPlace) {
        self.index.settled(place);
        self.streams.settled(place);
    }
}

/// Whether a round that answered `outcome` completed: it did when every step answered, even
/// when a step was damaged (`CYX_STO_CORRUPT`).
fn completed(outcome: &Result<(), Failure>) -> bool {
    outcome
        .as_ref()
        .err()
        .is_none_or(|failure| *failure == Failure::new(ErrorCode::STO_CORRUPT))
}

/// Follows the feeds of `shared` until it is stopping: each round hands what it read to the
/// index and the streams, notes when a complete round started (STO-5.10), then reads the
/// sessions named, tells the sessions held in memory (STO-7.7) and the streams of what changed.
/// A failure is met again at the next round.
pub(crate) async fn follow_feeds(shared: &'static Shared) {
    let view = SealedView::new(shared.store, &shared.values.keys, shared.randomness);
    let mut follower = Follower::new(
        &view,
        shared.clock,
        shared.randomness,
        shared.server.clone(),
    );
    let sinks = Sinks {
        index: &shared.index,
        streams: &shared.streams,
    };
    while !shared.is_stopping() {
        let started = shared.clock.monotonic();
        if completed(&follower.round(&sinks).await) {
            shared.round_completed(started);
        }
        let steps = shared.sealed_steps();
        let _ = shared.index.read_named(&steps).await;
        {
            let mut memory = shared.memory.lock().await;
            let _ = shared.index.tell(&mut memory);
        }
        let _ = shared.streams.read_noted(&steps).await;
        shared.clock.sleep(ROUND_EVERY).await;
    }
}

/// Reads the issuer at start, and again whenever it is due, until `shared` is stopping
/// (SGN-2.2, ADM-6.1).
pub(crate) async fn keep_issuer(shared: &'static Shared) {
    while !shared.is_stopping() {
        let _ = shared.issuer.refresh(&shared.issuer_source()).await;
        shared.clock.sleep(ISSUER_EVERY).await;
    }
}

#[cfg(test)]
mod tests {
    use ceyx_contracts::error::{ErrorCode, Failure};

    use super::completed;

    #[test]
    fn sto_5_10_a_round_with_a_damaged_step_completes_and_a_failed_one_does_not() {
        assert!(completed(&Ok(())));
        assert!(completed(&Err(Failure::new(ErrorCode::STO_CORRUPT))));
        assert!(!completed(&Err(Failure::internal())));
    }
}
