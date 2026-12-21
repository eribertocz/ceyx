//! The outcome a reader of the log receives (CON-15.4): `attempted` becomes `done` when the
//! sequence the act changes holds a step that names the record, `not_done` otherwise.

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordDocument, ActivityRecordOutcome, EndReason, Identity,
};
use ceyx_crypto::sha256;
use ceyx_storage::removal::end_reason_of;
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

use crate::chain::records::{hexadecimal, identity_of_bytes};

/// An outcome as a reader receives it (CON-15.7): never `attempted`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivered {
    /// Done.
    Done,
    /// Recorded first, and its item step was not made (CON-15.4).
    NotDone,
    /// Refused.
    Refused,
    /// Failed.
    Failed,
}

impl Delivered {
    /// The outcome of the record.
    #[must_use]
    pub const fn outcome(self) -> ActivityRecordOutcome {
        match self {
            Self::Done => ActivityRecordOutcome::Done,
            Self::NotDone => ActivityRecordOutcome::NotDone,
            Self::Refused => ActivityRecordOutcome::Refused,
            Self::Failed => ActivityRecordOutcome::Failed,
        }
    }
}

/// Where the step that decides an act is (CON-15.4).
enum Decided {
    /// A step of this sequence that names the record.
    Named(SequenceName),
    /// The step `forgotten` of the person's record, naming the record.
    Forgotten(SequenceName),
    /// No sequence: the act cannot have an item step.
    Nowhere,
}

/// The outcome `record` delivers (CON-15.4): its stored outcome, or, for `attempted`, `done`
/// when the sequence its act changes holds a step that names its `record_id`. With
/// `object.version`, only the step after the one whose body has that identity (CON-1.5) is read;
/// otherwise every step.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged; the failure of the store.
pub async fn delivered(
    store: &dyn ObjectStore,
    record: &ActivityRecordDocument,
) -> Result<Delivered, Failure> {
    match record.outcome {
        ActivityRecordOutcome::Attempted => {}
        ActivityRecordOutcome::Done => return Ok(Delivered::Done),
        ActivityRecordOutcome::NotDone => return Ok(Delivered::NotDone),
        ActivityRecordOutcome::Refused => return Ok(Delivered::Refused),
        ActivityRecordOutcome::Failed => return Ok(Delivered::Failed),
    }
    let (sequence, forgotten) = match decided_by(record)? {
        Decided::Named(sequence) => (sequence, false),
        Decided::Forgotten(sequence) => (sequence, true),
        Decided::Nowhere => return Ok(Delivered::NotDone),
    };
    let version = record
        .object
        .as_ref()
        .and_then(|object| object.version.as_ref());
    let record_id = record.record_id.as_str();
    let mut number = Some(StepNumber::FIRST);
    let mut after_version = version.is_none();
    while let Some(current) = number {
        let StepRead::Found(step) = read_step(store, &sequence, current).await? else {
            break;
        };
        if after_version {
            if names(&step, record_id, forgotten)? {
                return Ok(Delivered::Done);
            }
            if version.is_some() {
                break;
            }
        }
        after_version = after_version || is_version(&step, version)?;
        number = current.next();
    }
    Ok(Delivered::NotDone)
}

/// Whether the body of `step` has the identity `version` (CON-1.5).
fn is_version(step: &Step, version: Option<&Identity>) -> Result<bool, Failure> {
    let (Some(version), Some(body)) = (version, step.document().body.as_ref()) else {
        return Ok(false);
    };
    Ok(identity_of_bytes(&canonical_bytes(&body.as_read))? == *version)
}

/// Whether `step` names `record_id`, and is `forgotten` when `forgotten` is asked.
fn names(step: &Step, record_id: &str, forgotten: bool) -> Result<bool, Failure> {
    let named = step.document().record_id.as_deref() == Some(record_id);
    if !named || !forgotten {
        return Ok(named);
    }
    Ok(end_reason_of(step)? == Some(EndReason::Forgotten))
}

/// The sequence whose step decides `record` (CON-15.4).
fn decided_by(record: &ActivityRecordDocument) -> Result<Decided, Failure> {
    let object = record.object.as_ref();
    let id = object.and_then(|object| object.id.as_deref());
    let named = |prefix: &str| -> Result<Decided, Failure> {
        id.map_or(Ok(Decided::Nowhere), |id| {
            SequenceName::new(&format!("{prefix}{id}")).map(Decided::Named)
        })
    };
    match record.act {
        ActivityRecordAct::Import
        | ActivityRecordAct::Rename
        | ActivityRecordAct::SetTags
        | ActivityRecordAct::Move
        | ActivityRecordAct::Delete
        | ActivityRecordAct::Recover
        | ActivityRecordAct::Endorse
        | ActivityRecordAct::RemoveEndorsement
        | ActivityRecordAct::DeleteLibraryPanel => named("entries/"),
        ActivityRecordAct::CreateFolder
        | ActivityRecordAct::RenameFolder
        | ActivityRecordAct::MoveFolder
        | ActivityRecordAct::DeleteFolder
        | ActivityRecordAct::RecoverFolder
        | ActivityRecordAct::ReassignPersonalFolder => {
            SequenceName::new("folders").map(Decided::Named)
        }
        ActivityRecordAct::SetGrants => named("grants/"),
        ActivityRecordAct::ForgetPerson => {
            let Some(person) = object.and_then(|object| object.person.as_ref()) else {
                return Ok(Decided::Nowhere);
            };
            let pair = format!("{}\n{}", person.issuer, person.subject);
            let digest = hexadecimal(&sha256(pair.as_bytes()));
            SequenceName::new(&format!("people/{digest}")).map(Decided::Forgotten)
        }
        _ => Ok(Decided::Nowhere),
    }
}
