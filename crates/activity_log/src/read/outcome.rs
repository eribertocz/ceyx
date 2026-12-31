//! The outcome a reader of the log receives (CON-15.4): `attempted` becomes `done` when the
//! sequence the act changes holds a step that names the record, `not_done` otherwise.

use std::collections::BTreeMap;
use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordDocument, ActivityRecordOutcome, Identity,
};
use ceyx_crypto::sha256;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{ReadFuture, Several};
use ceyx_storage::work::wall_time_of;

use super::item_step::{ItemStep, item_step, last_item_step};
use super::kept::KeptSteps;
use crate::chain::failures::corrupt;
use crate::chain::records::hexadecimal;

/// How far apart the instants of a record and of a step written after it by another server may
/// be, far above the difference of two clocks that STO-4.5 allows (STO-1.8): a step older than
/// that is of before the record.
const CLOCKS_APART: Duration = Duration::from_mins(1);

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

/// A record `attempted` whose step is looked for.
struct Sought<'a> {
    /// Its position among the records given.
    position: usize,
    /// Its `record_id`.
    record_id: &'a str,
    /// The version it was made on.
    version: Option<&'a Identity>,
    /// Whether only the step `forgotten` decides it.
    forgotten: bool,
    /// When it was written.
    at: WallTime,
}

/// The outcome `record` delivers (CON-15.4), as [`outcomes`] gives it.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged; the failure of the store.
pub async fn delivered(
    store: &dyn ObjectStore,
    record: &ActivityRecordDocument,
) -> Result<Delivered, Failure> {
    let of_one = outcomes(store, &KeptSteps::default(), &[record]).await?;
    of_one.first().copied().ok_or_else(Failure::internal)
}

/// The outcome each of `records` delivers, in their order (CON-15.4): its stored outcome, or,
/// for `attempted`, `done` when the sequence its act changes holds a step that names its
/// `record_id`. With `object.version`, only the first step that is not void after each one
/// whose body has that identity (CON-1.5) decides, for a body can come back; otherwise every
/// step.
///
/// The sequences are read several at once, each one once, back from its end and never beyond
/// the oldest of its records; `kept` holds what was read.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged; the failure of the store.
pub(crate) async fn outcomes(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    records: &[&ActivityRecordDocument],
) -> Result<Vec<Delivered>, Failure> {
    let mut outcomes = Vec::with_capacity(records.len());
    let mut sought: BTreeMap<SequenceName, Vec<Sought<'_>>> = BTreeMap::new();
    for (position, record) in records.iter().enumerate() {
        outcomes.push(match record.outcome {
            ActivityRecordOutcome::Attempted | ActivityRecordOutcome::NotDone => Delivered::NotDone,
            ActivityRecordOutcome::Done => Delivered::Done,
            ActivityRecordOutcome::Refused => Delivered::Refused,
            ActivityRecordOutcome::Failed => Delivered::Failed,
        });
        if record.outcome != ActivityRecordOutcome::Attempted {
            continue;
        }
        let (sequence, forgotten) = match decided_by(record)? {
            Decided::Named(sequence) => (sequence, false),
            Decided::Forgotten(sequence) => (sequence, true),
            Decided::Nowhere => continue,
        };
        let object = record.object.as_ref();
        sought.entry(sequence).or_default().push(Sought {
            position,
            record_id: record.record_id.as_str(),
            version: object.and_then(|object| object.version.as_ref()),
            forgotten,
            at: wall_time_of(&record.at).ok_or_else(corrupt)?,
        });
    }
    let reads = sought
        .into_iter()
        .map(|(sequence, sought)| -> ReadFuture<'_, _> {
            Box::pin(done_in(store, kept, sequence, sought))
        });
    let mut reads = Several::new(reads);
    while let Some(done) = reads.next().await {
        for position in done? {
            if let Some(outcome) = outcomes.get_mut(position) {
                *outcome = Delivered::Done;
            }
        }
    }
    Ok(outcomes)
}

/// The positions of the records `sought` that are done, their acts all of the sequence
/// `sequence`: its steps are read back from its end until each is decided, or a step is older
/// than all of them.
async fn done_in(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    sequence: SequenceName,
    mut sought: Vec<Sought<'_>>,
) -> Result<Vec<usize>, Failure> {
    let oldest = sought.iter().map(|sought| sought.at).min();
    let mut done = Vec::new();
    let mut named: Option<Sought<'_>> = None;
    let mut current = last_item_step(store, kept, &sequence).await?;
    while let Some((number, step)) = current {
        if !step.is_void() {
            if let Some(later) = named.take()
                && later.version == step.body.as_ref()
            {
                done.push(later.position);
            }
            if let Some(found) = take_named(&mut sought, &step) {
                match found.version {
                    None => done.push(found.position),
                    Some(_) => named = Some(found),
                }
            }
        }
        let is_older = oldest
            .is_none_or(|oldest| (step.at + CLOCKS_APART).is_some_and(|latest| latest < oldest));
        if named.is_none() && (sought.is_empty() || is_older) {
            break;
        }
        let Some(previous) = number.previous() else {
            break;
        };
        current = item_step(store, kept, &sequence, previous)
            .await?
            .map(|step| (previous, step));
        if current.is_none() {
            // The step before was removed as an old one (STO-2.1), so the version cannot be
            // compared: the sequence holds a step that names the record.
            done.extend(named.take().map(|later| later.position));
        }
    }
    Ok(done)
}

/// Takes out of `sought` the record that `step` names and may decide.
fn take_named<'a>(sought: &mut Vec<Sought<'a>>, step: &ItemStep) -> Option<Sought<'a>> {
    let record_id = step.record_id.as_deref()?;
    let position = sought
        .iter()
        .position(|sought| sought.record_id == record_id)?;
    let found = sought.swap_remove(position);
    (step.is_forgotten || !found.forgotten).then_some(found)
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
        | ActivityRecordAct::DeleteLibraryPanel
        | ActivityRecordAct::Publish
        | ActivityRecordAct::Restore => named("entries/"),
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
