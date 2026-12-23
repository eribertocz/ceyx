//! What the recorder gives its chain writer, step after step, and the answer of each record: no
//! record is lost when the request that writes it ends first (STO-3.17, STO-8.1).

use std::collections::VecDeque;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordDocument, ActivityRecordOutcome};
use ceyx_storage::sequence::StepWriter;
use ceyx_telemetry::{ActivityOutcome, Metrics};
use tokio::sync::oneshot;

use crate::chain::ChainWriter;
use crate::chain::group::MOST_RECORDS;

/// A record waiting for its step, and who waits for it.
pub(super) struct Pending {
    /// The record.
    pub(super) record: ActivityRecordDocument,
    /// Where its outcome is sent; none for a record no act waits for.
    pub(super) answer: Option<oneshot::Sender<Result<(), Failure>>>,
}

impl Pending {
    /// Tells who waits for the record that it is in the chain.
    fn written(self) {
        if let Some(answer) = self.answer {
            let _ = answer.send(Ok(()));
        }
    }

    /// Tells who waits for the record that it was not written, because of `failure`; answers
    /// the record when nobody waits for it, or whoever did has gone.
    fn failed(self, failure: Failure) -> Option<Self> {
        let answer = match self.answer {
            Some(answer) => answer.send(Err(failure)).err().map(|_| ()),
            None => Some(()),
        };
        answer.map(|()| Self {
            record: self.record,
            answer: None,
        })
    }
}

/// The most records nobody waits for that are kept after their write failed, for the next one:
/// those of one step (STO-8.6). Over it the oldest go.
const MOST_KEPT: usize = MOST_RECORDS;

/// The chain writer, and the records given to it whose outcome is not known yet. They stay here
/// until it is, so that the end of the request that writes them, which are of other requests too,
/// loses none (STO-3.17): the next one that holds the writer goes on with them.
pub(super) struct Writing<'a> {
    /// The chain writer.
    chain: ChainWriter<'a>,
    /// The records given to it, in their order.
    given: VecDeque<Pending>,
}

impl<'a> Writing<'a> {
    /// The writer of the chains of the server of `steps`, with no record.
    pub(super) fn new(steps: StepWriter<'a>) -> Self {
        Self {
            chain: ChainWriter::new(steps),
            given: VecDeque::new(),
        }
    }

    /// Writes the records given before whose outcome is not known, then `waiting`, step after
    /// step, and tells each its outcome. Each record written is counted in `metrics` by its
    /// stored outcome (ADM-6.4). When a step fails, the others are not written: those nobody
    /// waits for are kept for the next write (STO-3.17).
    ///
    /// Between the answer of a step and the end of its records here nothing is awaited, so a
    /// call dropped leaves at most one step in doubt, which the chain writer settles.
    pub(super) async fn write(&mut self, waiting: Vec<Pending>, metrics: &Metrics) {
        self.given.extend(waiting);
        while !self.given.is_empty() {
            let next: Vec<&ActivityRecordDocument> = self
                .given
                .iter()
                .take(MOST_RECORDS)
                .map(|pending| &pending.record)
                .collect();
            match self.chain.write_next(&next).await {
                Ok(written) => {
                    let written = written.min(self.given.len());
                    for pending in self.given.drain(..written) {
                        metrics.activity_recorded(stored_outcome(&pending.record));
                        pending.written();
                    }
                }
                Err(failure) => {
                    let failed = std::mem::take(&mut self.given).into_iter();
                    let kept = failed.filter_map(|pending| pending.failed(failure));
                    self.given = kept.collect();
                    let over = self.given.len().saturating_sub(MOST_KEPT);
                    self.given.drain(..over);
                    break;
                }
            }
        }
    }

    /// Closes the open chain, as [`ChainWriter::close`].
    ///
    /// # Errors
    ///
    /// Those of [`ChainWriter::close`].
    pub(super) async fn close(&mut self) -> Result<(), Failure> {
        self.chain.close().await
    }
}

/// The stored outcome of `record`, as the metric counts it.
fn stored_outcome(record: &ActivityRecordDocument) -> ActivityOutcome {
    match record.outcome {
        ActivityRecordOutcome::Attempted => ActivityOutcome::Attempted,
        ActivityRecordOutcome::Refused => ActivityOutcome::Refused,
        ActivityRecordOutcome::Failed => ActivityOutcome::Failed,
        ActivityRecordOutcome::Done | ActivityRecordOutcome::NotDone => ActivityOutcome::Done,
    }
}
