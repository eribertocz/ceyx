//! The order of an act that the feed announces (STO-3.15), and its abandonment (STO-3.16).

use ceyx_contracts::error::Failure;

use super::deadline::{DeadlineStore, is_late};
use crate::feed::Outcome;
use crate::removal::end_reason_of;
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepNumber, StepPlace, StepWriter, WriteOutcome,
};
use crate::store::{ObjectStore, StoreFuture, unavailable};

/// The times an act starts from its first step: once, and once more after it was abandoned
/// (STO-3.16).
const MOST_STARTS: usize = 2;

/// The state an act read and checked (STO-3.15, step 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActState<T> {
    /// The sequence ended with a `ceyx.end`: the act answers as for something that does not
    /// exist (STO-9.8, CON-61.3).
    Gone,
    /// The state the act is made on.
    On {
        /// The last step read, the one the act's step follows (STO-3.9).
        after: Option<Step>,
        /// What the check found, for the content.
        checked: T,
    },
}

/// What the act's step holds besides its `record_id` (CON-37.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepContent {
    /// The body of the step, or the place a void step settles.
    pub holding: StepHolding,
    /// The claim the step commits (STO-3.12), if any.
    pub claim: Option<StepPlace>,
}

/// The parts of an act that are its caller's: reading and checking its state, and writing its
/// content.
pub trait ActPlan: Send + Sync {
    /// What the check found and the content needs.
    type Checked: Send + Sync;

    /// Reads from storage the state the act is made on and checks it (STO-3.15, step 1;
    /// STO-5.4). A refusal of the check is its failure, and nothing is written.
    fn read_and_check<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
    ) -> StoreFuture<'a, ActState<Self::Checked>>;

    /// Writes the content of the act (STO-3.15, step 3; STO-3.4) and answers what its step
    /// holds.
    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        checked: &'a Self::Checked,
    ) -> StoreFuture<'a, StepContent>;
}

/// The records an act writes besides its step, through the activity log and the feed of the
/// caller.
pub trait ActWitness: Send + Sync {
    /// Writes the activity record of the act with outcome `attempted` (STO-8.1) and the
    /// announcement of the step `place` (STO-5.1), waits for both, and answers the record's
    /// `record_id` (STO-3.15, step 2).
    fn announce<'a>(&'a self, place: &'a StepPlace) -> StoreFuture<'a, String>;

    /// Writes the feed record "done" of the step `place` with `outcome` (STO-3.15 step 5,
    /// STO-3.16).
    fn done<'a>(&'a self, place: &'a StepPlace, outcome: Outcome) -> StoreFuture<'a, ()>;
}

/// How an act ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActOutcome {
    /// It created its step, the commit point.
    Written(Step),
    /// Another writer took the step first (STO-3.3): the act is not done, and answers
    /// `conflict` or is tried again on the new state, as its caller decides.
    Taken(Step),
    /// The sequence is gone (STO-9.8, CON-61.3): the act answers as for something that does not
    /// exist (ERR-1.5).
    Gone,
}

/// How one start of an act ended.
enum Start {
    /// It ended.
    Ended(ActOutcome),
    /// It was abandoned (STO-3.16).
    Abandoned,
}

/// Runs the act `plan` on the sequence `sequence` in the order of STO-3.15: reads and checks
/// its state; writes its activity record and announcement and waits for both; writes its
/// content; creates its step, which names the `record_id`; writes "done" and answers. The
/// "create" of the step, and any repeat of it, is sent only within 10 seconds of the
/// announcement; after that the act is abandoned, "done" is written with outcome `abandoned`,
/// and the act starts once more from its first step (STO-3.16).
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when the act is abandoned a second time (STO-3.16); the failures of
/// `plan`, of `witness` and of [`StepWriter::write`].
pub async fn run_act<P: ActPlan>(
    writer: &StepWriter<'_>,
    sequence: &SequenceName,
    plan: &P,
    witness: &dyn ActWitness,
) -> Result<ActOutcome, Failure> {
    for _ in 0..MOST_STARTS {
        if let Start::Ended(outcome) = start(writer, sequence, plan, witness).await? {
            return Ok(outcome);
        }
    }
    Err(unavailable())
}

/// One start of the act `plan`, from its first step.
async fn start<P: ActPlan>(
    writer: &StepWriter<'_>,
    sequence: &SequenceName,
    plan: &P,
    witness: &dyn ActWitness,
) -> Result<Start, Failure> {
    let (after, checked) = match plan.read_and_check(writer.store).await? {
        ActState::Gone => return Ok(Start::Ended(ActOutcome::Gone)),
        ActState::On { after, checked } => (after, checked),
    };
    let place = StepPlace {
        sequence: sequence.clone(),
        number: after
            .as_ref()
            .map_or(Some(StepNumber::FIRST), |last| last.number().next())
            .ok_or_else(Failure::internal)?,
    };
    let announced = writer.clock.monotonic();
    let record_id = witness.announce(&place).await?;
    let content = plan.write_content(writer.store, &checked).await?;
    if is_late(writer.clock, announced) {
        witness.done(&place, Outcome::Abandoned).await?;
        return Ok(Start::Abandoned);
    }
    let store = DeadlineStore::new(writer.store, writer.clock, announced);
    let timed = StepWriter {
        store: &store,
        clock: writer.clock,
        randomness: writer.randomness,
        server: writer.server.clone(),
    };
    let step = NewStep {
        holding: content.holding,
        record_id: Some(record_id),
        claim: content.claim,
    };
    let written = timed.write(sequence, after.as_ref(), step).await;
    let outcome = match written {
        Ok(WriteOutcome::Written(step)) => {
            witness.done(&place, Outcome::Done).await?;
            return Ok(Start::Ended(ActOutcome::Written(step)));
        }
        Ok(WriteOutcome::Taken(step)) if end_reason_of(&step)?.is_some() => ActOutcome::Gone,
        Ok(WriteOutcome::Taken(step)) => ActOutcome::Taken(step),
        Err(_) if store.was_late() => {
            witness.done(&place, Outcome::Abandoned).await?;
            return Ok(Start::Abandoned);
        }
        Err(failure) => return Err(failure),
    };
    witness.done(&place, Outcome::Abandoned).await?;
    Ok(Start::Ended(outcome))
}
