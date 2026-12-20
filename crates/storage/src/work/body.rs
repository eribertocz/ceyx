//! The body of a step of a work sequence, a `ceyx.work_step` (CON-53.2), read and written
//! strictly.

use ceyx_contracts::document::{ContractName, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Date, StepBody, WorkStepContentName, WorkStepContract, WorkStepDocument, WorkStepPhase,
    WorkStepWork, read_work_step, write_work_step,
};

use super::Work;
use crate::removal::strict::{BODY_VERSION, ContractLimits, state_body, state_document};
use crate::removal::{content_name_of, written_parts};
use crate::sequence::{ContentName, Step};
use crate::store::corrupt;

/// The limits of a `ceyx.work_step` (CON-53.5): 1 KB, depth 2.
const WORK_LIMITS: ContractLimits = ContractLimits {
    bytes: 1_000,
    depth: 2,
};

/// The phase of a cleaning turn (CON-53.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleaningPhase {
    /// `condemn` (STO-9.5).
    Condemn,
    /// `delete` (STO-9.7).
    Delete,
}

/// The phase of a verification turn (CON-53.2, CON-53.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerificationPhase {
    /// `start`: the turn is taken.
    Start,
    /// `done`, with the number of damaged content objects found (STO-11.6).
    Done {
        /// The number of damaged content objects.
        damaged: u64,
    },
}

/// What a step of a work sequence says (CON-53.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkStep {
    /// A step of `snapshots`, naming its `ceyx.snapshot` (CON-54).
    Snapshots {
        /// The content name of the snapshot.
        snapshot: ContentName,
    },
    /// A step of `day_close`, of the UTC day the turn closes (STO-8.4).
    DayClose {
        /// The day.
        day: Date,
    },
    /// A step of `cleaning`.
    Cleaning {
        /// Its phase.
        phase: CleaningPhase,
        /// The content name of the `ceyx.condemned` list (CON-56).
        condemned: ContentName,
    },
    /// A step of `verification`.
    Verification(VerificationPhase),
}

impl WorkStep {
    /// The work the step is of.
    #[must_use]
    pub const fn work(&self) -> Work {
        match self {
            Self::Snapshots { .. } => Work::Snapshots,
            Self::DayClose { .. } => Work::DayClose,
            Self::Cleaning { .. } => Work::Cleaning,
            Self::Verification(_) => Work::Verification,
        }
    }
}

/// The content name `written` holds.
fn content_of(written: &WorkStepContentName) -> Result<ContentName, Failure> {
    content_name_of(&written.sha256, written.generation).ok_or_else(corrupt)
}

/// `name` as a body writes it.
fn written(name: &ContentName) -> Result<WorkStepContentName, Failure> {
    let (sha256, generation) = written_parts(name)?;
    Ok(WorkStepContentName { generation, sha256 })
}

/// The work `written` names.
const fn work_of(written: WorkStepWork) -> Work {
    match written {
        WorkStepWork::Snapshots => Work::Snapshots,
        WorkStepWork::DayClose => Work::DayClose,
        WorkStepWork::Cleaning => Work::Cleaning,
        WorkStepWork::Verification => Work::Verification,
    }
}

/// What the state step `step` of the sequence of `work` says (CON-53.1, CON-53.2).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state` holding a `ceyx.work_step`, its `work`
/// differs from `work`, or its `phase` is not one of its work (CON-53.1, CON-53.2).
pub(super) fn work_step_of(step: &Step, work: Work) -> Result<WorkStep, Failure> {
    let read = state_document(step, ContractName::WorkStep, WORK_LIMITS)?;
    let document = read_work_step(&read).map_err(|_| corrupt())?;
    if work_of(document.work) != work {
        return Err(corrupt());
    }
    let condemned = document.condemned.as_ref().map(content_of).transpose()?;
    let read = match (document.work, document.phase, condemned) {
        (WorkStepWork::Snapshots, _, _) => WorkStep::Snapshots {
            snapshot: content_of(document.snapshot.as_ref().ok_or_else(corrupt)?)?,
        },
        (WorkStepWork::DayClose, _, _) => WorkStep::DayClose {
            day: document.day.ok_or_else(corrupt)?,
        },
        (WorkStepWork::Cleaning, Some(WorkStepPhase::Condemn), Some(condemned)) => {
            WorkStep::Cleaning {
                phase: CleaningPhase::Condemn,
                condemned,
            }
        }
        (WorkStepWork::Cleaning, Some(WorkStepPhase::Delete), Some(condemned)) => {
            WorkStep::Cleaning {
                phase: CleaningPhase::Delete,
                condemned,
            }
        }
        (WorkStepWork::Verification, Some(WorkStepPhase::Start), _) => {
            WorkStep::Verification(VerificationPhase::Start)
        }
        (WorkStepWork::Verification, Some(WorkStepPhase::Done), _) => {
            let damaged = document.damaged.ok_or_else(corrupt)?.get();
            WorkStep::Verification(VerificationPhase::Done {
                damaged: u64::try_from(damaged).map_err(|_| corrupt())?,
            })
        }
        _ => return Err(corrupt()),
    };
    Ok(read)
}

/// The document of `step` (CON-53.2).
fn document_of(step: &WorkStep) -> Result<WorkStepDocument, Failure> {
    let mut document = WorkStepDocument {
        condemned: None,
        contract: WorkStepContract::CeyxWorkStep,
        contract_version: BODY_VERSION.to_owned(),
        damaged: None,
        day: None,
        phase: None,
        snapshot: None,
        work: WorkStepWork::Snapshots,
    };
    match step {
        WorkStep::Snapshots { snapshot } => document.snapshot = Some(written(snapshot)?),
        WorkStep::DayClose { day } => {
            document.work = WorkStepWork::DayClose;
            document.day = Some(day.clone());
        }
        WorkStep::Cleaning { phase, condemned } => {
            document.work = WorkStepWork::Cleaning;
            document.condemned = Some(written(condemned)?);
            document.phase = Some(match phase {
                CleaningPhase::Condemn => WorkStepPhase::Condemn,
                CleaningPhase::Delete => WorkStepPhase::Delete,
            });
        }
        WorkStep::Verification(phase) => {
            document.work = WorkStepWork::Verification;
            match phase {
                VerificationPhase::Start => document.phase = Some(WorkStepPhase::Start),
                VerificationPhase::Done { damaged } => {
                    document.phase = Some(WorkStepPhase::Done);
                    let damaged = i64::try_from(*damaged).ok().and_then(SafeInteger::new);
                    document.damaged = Some(damaged.ok_or_else(Failure::internal)?);
                }
            }
        }
    }
    Ok(document)
}

/// The body of the step `step` (CON-53.2).
///
/// # Errors
///
/// [`Failure::internal`] when `damaged` is above 9 007 199 254 740 991, or the body would not
/// read back: a defect of the caller.
pub(super) fn work_body(step: &WorkStep) -> Result<StepBody, Failure> {
    let tree = write_work_step(&document_of(step)?);
    state_body(tree, ContractName::WorkStep, WORK_LIMITS, |read| {
        read_work_step(read).is_ok()
    })
}
