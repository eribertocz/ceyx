//! Writing a step, and how its "create" is decided (STO-3.3, STO-3.8, STO-3.9, STO-3.11,
//! CON-37.4).

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{StepBody, StepDocument, Uuid};

use super::content::MOST_SENDS;
use super::names::{SequenceName, StepNumber};
use super::step::{Step, StepRead, read_step};
use super::step_bytes::{Writer, build_step};
use crate::store::{CreateOutcome, ObjectName, ObjectStore, corrupt, unavailable};

/// A step of a sequence, named by its sequence and number: what a void step settles
/// (STO-3.11) or the step of a name claim a step commits (STO-3.12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepPlace {
    /// The sequence.
    pub sequence: SequenceName,
    /// The number of the step.
    pub number: StepNumber,
}

/// What a step holds (CON-37.2): its `kind` and, with it, its `body` or what it settles, so
/// that they never disagree (STO-3.10, STO-3.11). Which sequences may hold changes is the
/// caller's business.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepHolding {
    /// `state`: the body is the whole state of the sequence.
    State(StepBody),
    /// `change`: the body is one change.
    Change(StepBody),
    /// `void`: the step changes nothing and settles the step named (STO-3.11).
    Void(StepPlace),
}

/// A step to write: what it holds, and the optional `record_id` and `claim` of its act
/// (CON-37.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewStep {
    /// What the step holds.
    pub holding: StepHolding,
    /// The `record_id` of the activity record of the act (STO-3.15).
    pub record_id: Option<String>,
    /// The step of the name claim this step commits (STO-3.12).
    pub claim: Option<StepPlace>,
}

/// The outcome of writing a step (STO-3.3, STO-3.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteOutcome {
    /// The step this writer created: its act is done.
    Written(Step),
    /// The step another writer created at that number, read and checked: this writer's act is
    /// not done (STO-3.3, STO-3.11).
    Taken(Step),
}

/// Writes the steps of one server, from its store, its ports and its feed identity.
pub struct StepWriter<'a> {
    /// The store.
    pub store: &'a dyn ObjectStore,
    /// The clock port.
    pub clock: &'a dyn Clock,
    /// The randomness port.
    pub randomness: &'a dyn Randomness,
    /// The feed identity of the server (STO-5.1).
    pub server: Uuid,
}

impl StepWriter<'_> {
    /// Writes `step` in `sequence` as the step after `after`, the last step this caller read
    /// of it, or as step 1 when `after` is `None` (STO-3.9). A void step is written the same
    /// way, after the step read before the number it takes (STO-3.11).
    ///
    /// The step is sent with "create" (CON-37.4). "Exists", or an answer that is not clear,
    /// leads to reading the step: present with this act's `write_id` is written; with another
    /// one, taken; absent after an answer that is not clear, the same bytes are sent again, at
    /// most three sends in all (STO-3.8). A time-out is never taken. A step taken is a conflict and
    /// a void step written a void step in the counts of the store (ADM-6.4).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `after` is of another sequence or the last step, or for the
    /// defects of the caller [`build_step`] names; `CYX_STO_UNAVAILABLE` when the third answer
    /// is still not clear and the step is absent, or when a read fails; `CYX_STO_CORRUPT` when
    /// the step read is damaged.
    pub async fn write(
        &self,
        sequence: &SequenceName,
        after: Option<&Step>,
        step: NewStep,
    ) -> Result<WriteOutcome, Failure> {
        let number = match after {
            None => StepNumber::FIRST,
            Some(last) if last.sequence() == sequence => {
                last.number().next().ok_or_else(Failure::internal)?
            }
            Some(_) => return Err(Failure::internal()),
        };
        let writer = Writer {
            clock: self.clock,
            randomness: self.randomness,
            server: &self.server,
        };
        let is_void = matches!(step.holding, StepHolding::Void(_));
        let (document, bytes) = build_step(&writer, sequence, number, step)?;
        let object = sequence.step_object(number)?;
        let attempt = Attempt {
            store: self.store,
            sequence,
            number,
            object: &object,
        };
        let outcome = attempt.send(document, &bytes).await?;
        if let Some(telemetry) = self.store.telemetry() {
            match &outcome {
                WriteOutcome::Taken(_) => telemetry.conflict(),
                WriteOutcome::Written(_) if is_void => telemetry.void_step(),
                WriteOutcome::Written(_) => {}
            }
        }
        Ok(outcome)
    }
}

/// One step being sent.
struct Attempt<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The sequence of the step.
    sequence: &'a SequenceName,
    /// The number of the step.
    number: StepNumber,
    /// The object name of the step.
    object: &'a ObjectName,
}

impl Attempt<'_> {
    /// Sends `bytes`, the canonical form of `document`, and decides the create (STO-3.8).
    async fn send(&self, document: StepDocument, bytes: &[u8]) -> Result<WriteOutcome, Failure> {
        for _ in 0..MOST_SENDS {
            match self.store.create(self.object, bytes.to_vec()).await? {
                CreateOutcome::Created => {
                    let step = Step::checked(self.sequence.clone(), self.number, document);
                    return Ok(WriteOutcome::Written(step));
                }
                CreateOutcome::Exists => {
                    return match self.read().await? {
                        StepRead::Found(found) => Ok(decide(found, &document)),
                        StepRead::Absent => Err(unavailable()),
                    };
                }
                CreateOutcome::Unclear => {
                    if let StepRead::Found(found) = self.read().await? {
                        return Ok(decide(found, &document));
                    }
                }
            }
        }
        Err(unavailable())
    }

    /// Reads the step after a create (PRF-5.3). A damaged step is `CYX_STO_CORRUPT`; any other
    /// failure of the read is `CYX_STO_UNAVAILABLE` (STO-3.8).
    async fn read(&self) -> Result<StepRead, Failure> {
        read_step(self.store, self.sequence, self.number)
            .await
            .map_err(|failure| {
                if failure.code_text() == corrupt().code_text() {
                    failure
                } else {
                    unavailable()
                }
            })
    }
}

/// Written when `found` holds the `write_id` of `own`, the document this act sent; taken
/// otherwise (STO-3.3, STO-3.8).
fn decide(found: Step, own: &StepDocument) -> WriteOutcome {
    if found.document().write_id == own.write_id {
        WriteOutcome::Written(found)
    } else {
        WriteOutcome::Taken(found)
    }
}
