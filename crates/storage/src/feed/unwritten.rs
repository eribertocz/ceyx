//! The records of the writes of a feed that failed, kept until they are in a feed: the one they
//! were given for or, when another server closed it, the new one (STO-5.9). So no server misses
//! the notice of a session that ended because the write of that notice failed (STO-5.10).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepBody;

use super::body::read_feed_step;
use super::record::{FeedRecord, Notice};
use crate::sequence::{SequenceName, StepNumber, StepRead, read_step};
use crate::store::ObjectStore;

/// The most records kept. Over it the oldest record goes that tells the other servers nothing
/// they do not find by themselves: an announcement, whose act was not done, a "done", whose step
/// they read (STO-5.8), a presence or the step of a draft or of a work. The notice of a session
/// goes only when nothing else is kept: 10 000 later ones came then, and every server reads a
/// session it holds again at least every 5 minutes (STO-7.7).
pub(super) const MOST_KEPT: usize = 10_000;

/// The step whose answer was not known.
struct InDoubt {
    /// The number it was sent with.
    number: StepNumber,
    /// Its body.
    body: StepBody,
}

/// The records kept, in the order they were given.
#[derive(Default)]
pub(super) struct Unwritten {
    /// The records of the writes that failed.
    records: Vec<FeedRecord>,
    /// The records of the write in course that are not in a feed yet. When it is dropped, they
    /// are here still, and the next one keeps them (STO-3.17).
    in_course: Vec<FeedRecord>,
    /// The last step sent, when its answer was not known: some of the records may be in it.
    in_doubt: Option<InDoubt>,
}

impl Unwritten {
    /// The records kept, in order.
    pub(super) fn records(&self) -> &[FeedRecord] {
        &self.records
    }

    /// Whether no record waits for the next write.
    pub(super) fn is_empty(&self) -> bool {
        self.records.is_empty() && self.in_course.is_empty()
    }

    /// Takes `records`, those of a write that begins, after keeping those of the one before,
    /// when it was dropped or failed.
    pub(super) fn begin(&mut self, records: Vec<FeedRecord>) {
        let left = std::mem::replace(&mut self.in_course, records);
        self.keep(left);
    }

    /// Notes that the first `count` records of the write in course are in a feed.
    pub(super) fn advance(&mut self, count: usize) {
        self.in_course.drain(..count.min(self.in_course.len()));
    }

    /// Keeps `records`, at most [`MOST_KEPT`] in all, the last notice of each thing alone. A
    /// sign of life is not kept: it is due again, and says how the server is when it is written
    /// (STO-7.5).
    pub(super) fn keep(&mut self, records: Vec<FeedRecord>) {
        let lasting = |record: &FeedRecord| !matches!(record, FeedRecord::Alive { .. });
        for record in records.into_iter().filter(lasting) {
            self.records.retain(|kept| !says_again(&record, kept));
            self.records.push(record);
            if self.records.len() > MOST_KEPT {
                let least = self.records.iter().position(|kept| !is_of_a_session(kept));
                self.records.remove(least.unwrap_or(0));
            }
        }
    }

    /// Notes that the answer of the step `number`, about to be sent with `body`, is not known.
    pub(super) fn doubt(&mut self, number: StepNumber, body: StepBody) {
        self.in_doubt = Some(InDoubt { number, body });
    }

    /// Notes that the answer of the step in doubt is known.
    pub(super) fn answered(&mut self) {
        self.in_doubt = None;
    }

    /// Settles the step in doubt, once the end of `feed`, where it was sent, is read: when it is
    /// in the feed, its records are written.
    ///
    /// # Errors
    ///
    /// The failure of reading the step, and then it stays in doubt.
    pub(super) async fn settle(
        &mut self,
        store: &dyn ObjectStore,
        feed: &SequenceName,
    ) -> Result<(), Failure> {
        if let Some(sent) = &self.in_doubt
            && let StepRead::Found(step) = read_step(store, feed, sent.number).await?
            && step.document().body.as_ref() == Some(&sent.body)
        {
            let written = read_feed_step(&step)?;
            self.records.retain(|kept| !written.contains(kept));
        }
        self.in_doubt = None;
        Ok(())
    }

    /// Notes that the first `count` records kept are in the feed.
    pub(super) fn written(&mut self, count: usize) {
        self.records.drain(..count.min(self.records.len()));
    }
}

/// Whether `later` says again what `earlier` said: the same record, or a later notice of the
/// same draft, work, session or presence (STO-5.11).
fn says_again(later: &FeedRecord, earlier: &FeedRecord) -> bool {
    match (later, earlier) {
        (FeedRecord::Notice(later), FeedRecord::Notice(earlier)) => match (later, earlier) {
            (
                Notice::DraftStep { sequence, .. },
                Notice::DraftStep {
                    sequence: other, ..
                },
            )
            | (
                Notice::WorkStep { sequence, .. },
                Notice::WorkStep {
                    sequence: other, ..
                },
            )
            | (
                Notice::SessionStep { sequence, .. },
                Notice::SessionStep {
                    sequence: other, ..
                },
            ) => sequence == other,
            (
                Notice::Presence { draft, session, .. },
                Notice::Presence {
                    draft: other_draft,
                    session: other_session,
                    ..
                },
            ) => draft == other_draft && session == other_session,
            _ => false,
        },
        _ => later == earlier,
    }
}

/// Whether `record` is the notice of a step of a session (STO-7.1).
const fn is_of_a_session(record: &FeedRecord) -> bool {
    matches!(record, FeedRecord::Notice(Notice::SessionStep { .. }))
}
