//! A feed followed, and reading its steps in order (STO-5.3, STO-3.7, STO-3.9, STO-7.5).

use ceyx_clock_and_randomness::{MonotonicInstant, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Identity, Uuid};
use ceyx_storage::feed::{FeedRecord, Outcome, Version, read_feed_step};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepPlace};

use super::FeedSink;
use super::ahead::{Ended, FeedRead, read_feeds};
use super::ports::{Damage, Ports};
use super::settle::Unsettled;
use super::standing::Standing;

/// The prefix of the name of a feed, before its feed identity (STO-2.3).
pub(super) const FEED_PREFIX: &str = "feeds/";

/// The last sign of life read from a feed (STO-7.5).
pub(super) struct SignOfLife {
    /// This server's monotonic instant of reading it.
    pub(super) at: MonotonicInstant,
    /// This server's wall time of reading it: the instant Health shows (CON-67.5).
    pub(super) read_at: WallTime,
    /// The Ceyx version it gave.
    pub(super) version: Version,
    /// The hash of its configuration of roles and keys it gave.
    pub(super) configuration: Identity,
}

/// A feed this server follows.
pub(super) struct Followed {
    /// The feed identity of its server.
    pub(super) identity: Uuid,
    /// The feed, `feeds/<identity>`.
    pub(super) sequence: SequenceName,
    /// The number of the last step read, or of the one the follower began after (STO-5.5);
    /// `None` before its first.
    pub(super) position: Option<StepNumber>,
    /// The last step read, `None` until this follower reads one.
    pub(super) last: Option<Step>,
    /// The instant this server first followed it.
    pub(super) since: MonotonicInstant,
    /// The last sign of life read, if any.
    pub(super) sign: Option<SignOfLife>,
    /// Whether the last record read is `leaving` or `closed` (STO-5.9, STO-7.8).
    pub(super) ended: bool,
    /// Whether it ended and a round found no step after its end: it is no longer read.
    pub(super) finished: bool,
    /// How far it was read (STO-5.17).
    pub(super) standing: Standing,
}

impl Followed {
    /// The feed of `identity`, followed from its step 1 from `since` (STO-5.9).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `feeds/<identity>` is not a sequence name, which the form of
    /// a uuid excludes.
    pub(super) fn new(identity: Uuid, since: MonotonicInstant) -> Result<Self, Failure> {
        let sequence = SequenceName::new(&format!("{FEED_PREFIX}{}", identity.as_str()))?;
        Ok(Self {
            identity,
            sequence,
            position: None,
            last: None,
            since,
            sign: None,
            ended: false,
            finished: false,
            standing: Standing::new(since),
        })
    }

    /// The instant of its last sign of life, or of when it was first followed (STO-7.5).
    pub(super) fn last_sign(&self) -> MonotonicInstant {
        self.sign.as_ref().map_or(self.since, |sign| sign.at)
    }

    /// The number of the step after the last one read, `None` after the last number.
    pub(super) fn next_number(&self) -> Option<StepNumber> {
        self.position
            .map_or(Some(StepNumber::FIRST), StepNumber::next)
    }
}

/// What a round hands and keeps as it reads a feed.
pub(super) struct Reading<'a, 'p> {
    /// The ports of this server.
    pub(super) ports: &'a Ports<'p>,
    /// The announcements not yet settled.
    pub(super) unsettled: &'a mut Unsettled,
    /// The sink of the index.
    pub(super) sink: &'a dyn FeedSink,
    /// Whether a damaged step was found.
    pub(super) damage: &'a mut Damage,
    /// The start of the round.
    pub(super) started: MonotonicInstant,
}

impl Reading<'_, '_> {
    /// Reads the steps of `feed` after the last one read, while one is found (STO-5.3), ahead
    /// by batches, each taken by [`Self::take`].
    ///
    /// # Errors
    ///
    /// The failure of the store, other than a damaged step.
    pub(super) async fn read_on(&mut self, feed: &mut Followed) -> Result<(), Failure> {
        let read = read_feeds(self.ports.store, std::slice::from_ref(feed)).await;
        match read.into_iter().next() {
            Some(read) => self.take(feed, read),
            None => Ok(()),
        }
    }

    /// Takes the steps `read` of `feed`, in number order, each handed to the sink. A damaged
    /// step stops the taking there, to be read again at the next round (STO-3.7); the steps
    /// read after it are dropped, and the feed stands there
    /// (STO-5.17). An ended feed with no step after its end is finished.
    ///
    /// # Errors
    ///
    /// The failure of the store that ended the reading, other than a damaged step.
    pub(super) fn take(&mut self, feed: &mut Followed, read: FeedRead) -> Result<(), Failure> {
        for step in read.steps {
            if !self.accept(feed, step) {
                return Ok(());
            }
        }
        match read.ended {
            Ended::Absent => {
                feed.finished = feed.ended;
                feed.standing.read_whole(self.started);
            }
            Ended::LastNumber => feed.standing.read_whole(self.started),
            Ended::Damaged => {
                feed.standing.stopped(feed.next_number());
                self.damage.mark();
            }
            Ended::Failed(failure) => return Err(failure),
        }
        Ok(())
    }

    /// Takes `step`, the step after the last one read of `feed`: hands its records to the sink
    /// and notes its announcements, abandoned acts, signs of life and end. `false`, with
    /// nothing taken, when its body is damaged (CON-39.3).
    pub(super) fn accept(&mut self, feed: &mut Followed, step: Step) -> bool {
        let Ok(records) = read_feed_step(&step) else {
            feed.standing.stopped(Some(step.number()));
            self.damage.mark();
            return false;
        };
        let place = StepPlace {
            sequence: feed.sequence.clone(),
            number: step.number(),
        };
        self.sink.record(&feed.identity, &place, &records);
        let now = self.ports.clock.monotonic();
        for record in &records {
            self.note(feed, record, now);
        }
        feed.ended = records.last().is_some_and(FeedRecord::ends_the_feed);
        feed.position = Some(step.number());
        feed.last = Some(step);
        true
    }

    /// Notes what `record`, read at `now`, means for the follower (STO-5.8, STO-7.5).
    fn note(&mut self, feed: &mut Followed, record: &FeedRecord, now: MonotonicInstant) {
        match record {
            FeedRecord::Announcement { sequence, number } => {
                self.unsettled.announce(place_of(sequence, *number), now);
            }
            FeedRecord::Done {
                sequence,
                number,
                outcome: Outcome::Abandoned,
            } => {
                let place = place_of(sequence, *number);
                if self.unsettled.settle(&place) {
                    self.sink.settled(&place);
                }
            }
            FeedRecord::Alive {
                version,
                configuration,
                ..
            } => {
                feed.sign = Some(SignOfLife {
                    at: now,
                    read_at: self.ports.clock.wall_time(),
                    version: version.clone(),
                    configuration: configuration.clone(),
                });
            }
            FeedRecord::Done { .. }
            | FeedRecord::Notice(_)
            | FeedRecord::Leaving
            | FeedRecord::Closed => {}
        }
    }
}

/// The place of step `number` of `sequence`.
fn place_of(sequence: &SequenceName, number: StepNumber) -> StepPlace {
    StepPlace {
        sequence: sequence.clone(),
        number,
    }
}
