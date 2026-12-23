//! Giving an item a name in a folder through its claim, and releasing the name it left
//! (STO-3.12, CON-52.3).

use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};

use super::body::{ClaimState, claim_body, claim_state_of};
use super::name::ClaimName;
use crate::removal::end_reason_of;
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepPlace, StepRead, StepWriter, WriteOutcome,
    end_of, read_step, state_of,
};
use crate::store::{ObjectStore, StoreFuture};
use crate::work::{has_passed, step_time};

/// The prefix of the sequences of entries (STO-2.3), the items that claim names.
const ENTRIES_PREFIX: &str = "entries/";

/// The age under which a pending claim still holds its name (STO-3.12).
const PENDING_FOR: Duration = Duration::from_secs(10);

/// What the caller knows of the items, for step 1 of STO-3.12. Storage never folds or compares
/// a name itself.
pub trait ClaimHolders: Send + Sync {
    /// Whether the state of `item` has the folder and the name of `claim` (STO-3.12).
    fn holds<'a>(&'a self, item: &'a Identifier, claim: &'a ClaimName) -> StoreFuture<'a, bool>;
}

/// How a claim reads for an item that asks for its name (STO-3.12, step 1).
enum Reading {
    /// Absent, released, of the same item, or over: the name may be claimed.
    Free,
    /// Held by another item: `CYX_LIB_NAME_TAKEN`.
    Held,
    /// Claimed by `holder` in the step `claim`, which no step of `holder` names.
    Pending {
        /// The item that claimed the name.
        holder: Identifier,
        /// The step that claimed it.
        claim: Step,
    },
}

/// The sequence of the item `item`, `entries/<id>` (STO-2.3).
fn item_sequence(item: &Identifier) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("{ENTRIES_PREFIX}{}", item.as_str()))
}

/// The place of `step`.
fn place_of(step: &Step) -> StepPlace {
    StepPlace {
        sequence: step.sequence().clone(),
        number: step.number(),
    }
}

/// Whether the step `step` names the place `place`, in its `claim` or its `settles`.
fn names(step: &Step, place: &StepPlace) -> bool {
    let document = step.document();
    let same = |sequence: &str, number: i64| {
        sequence == place.sequence.as_str()
            && u64::try_from(number).ok() == Some(place.number.get())
    };
    document
        .claim
        .as_ref()
        .is_some_and(|claim| same(&claim.sequence, claim.number.get()))
        || document
            .settles
            .as_ref()
            .is_some_and(|settles| same(&settles.sequence, settles.number.get()))
}

/// Whether a step of the sequence `sequence`, read back from `last`, names `place`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step on the way is absent or damaged; the failure of the store.
async fn named_in(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    last: Option<Step>,
    place: &StepPlace,
) -> Result<bool, Failure> {
    let mut current = last;
    while let Some(step) = current {
        if names(&step, place) {
            return Ok(true);
        }
        current = match step.number().previous() {
            None => None,
            Some(previous) => match read_step(store, sequence, previous).await? {
                StepRead::Found(found) => Some(found),
                StepRead::Absent => return Err(crate::store::corrupt()),
            },
        };
    }
    Ok(false)
}

/// How the claim whose state is `state` reads for `item` (STO-3.12, step 1).
async fn reading(
    store: &dyn ObjectStore,
    holders: &dyn ClaimHolders,
    claim: &ClaimName,
    state: Option<Step>,
    item: &Identifier,
) -> Result<Reading, Failure> {
    let Some(step) = state else {
        return Ok(Reading::Free);
    };
    let holder = match claim_state_of(&step)? {
        ClaimState::Released => return Ok(Reading::Free),
        ClaimState::Claimed(holder) if &holder == item => return Ok(Reading::Free),
        ClaimState::Claimed(holder) => holder,
    };
    // The steps before the name: a holder that commits between the two reads then holds the name
    // or is still pending. The other way round its claim would look over.
    let sequence = item_sequence(&holder)?;
    let last = end_of(store, &sequence).await?;
    if is_gone(last.as_ref())? {
        return Ok(Reading::Free);
    }
    let named = named_in(store, &sequence, last, &place_of(&step)).await?;
    if holders.holds(&holder, claim).await? {
        return Ok(Reading::Held);
    }
    if named {
        return Ok(Reading::Free);
    }
    Ok(Reading::Pending {
        holder,
        claim: step,
    })
}

/// Whether the sequence of an item, whose last step is `last`, ended: the item is gone, its
/// claims are over, and no step follows that one (CON-61.1, CON-61.3).
///
/// # Errors
///
/// As [`end_reason_of`].
fn is_gone(last: Option<&Step>) -> Result<bool, Failure> {
    last.map_or(Ok(false), |step| {
        end_reason_of(step).map(|reason| reason.is_some())
    })
}

/// Settles the pending claim `claim` of `holder`: a void step that names it in the holder's
/// sequence, after its last step (STO-3.12 step 2, STO-3.11). "Create" decides between it and
/// a late step of the holder; the claim is read again either way.
async fn settle(writer: &StepWriter<'_>, holder: &Identifier, claim: &Step) -> Result<(), Failure> {
    let sequence = item_sequence(holder)?;
    let last = end_of(writer.store, &sequence).await?;
    if is_gone(last.as_ref())? {
        return Ok(());
    }
    let step = NewStep {
        holding: StepHolding::Void(place_of(claim)),
        record_id: None,
        claim: None,
    };
    writer.write(&sequence, last.as_ref(), step).await?;
    Ok(())
}

/// Claims the name of `claim` for `item` (STO-3.12, steps 1 to 3): reads the claim; answers
/// `CYX_LIB_NAME_TAKEN` when another item holds it, or claimed it less than 10 seconds ago in a
/// step none of its steps names; settles an older such claim with a void step and reads again;
/// then creates the next step of the claim, `claimed` by `item`. A step another server took
/// first is read as a new state. The answer is the place of the `claimed` step, which the
/// item's step, the commit point, names in `claim` (CON-52.3).
///
/// # Errors
///
/// `CYX_LIB_NAME_TAKEN` as above (CON-16.3); `CYX_STO_CORRUPT` when a step read is damaged;
/// the failures of `holders`, of the store and of [`StepWriter::write`].
pub async fn claim_name(
    writer: &StepWriter<'_>,
    holders: &dyn ClaimHolders,
    claim: &ClaimName,
    item: &Identifier,
) -> Result<StepPlace, Failure> {
    loop {
        let last = end_of(writer.store, claim.sequence()).await?;
        let state = state_of(writer.store, last.clone()).await?;
        match reading(writer.store, holders, claim, state, item).await? {
            Reading::Free => {}
            Reading::Held => return Err(Failure::new(ErrorCode::LIB_NAME_TAKEN)),
            Reading::Pending { holder, claim } => {
                let since = step_time(&claim).ok_or_else(crate::store::corrupt)?;
                if !has_passed(writer.clock, since, PENDING_FOR) {
                    return Err(Failure::new(ErrorCode::LIB_NAME_TAKEN));
                }
                settle(writer, &holder, &claim).await?;
                continue;
            }
        }
        let step = NewStep {
            holding: StepHolding::State(claim_body(&ClaimState::Claimed(item.clone()))?),
            record_id: None,
            claim: None,
        };
        if let WriteOutcome::Written(step) =
            writer.write(claim.sequence(), last.as_ref(), step).await?
        {
            return Ok(place_of(&step));
        }
    }
}

/// Releases the name of `claim` that `item` left (STO-3.12 step 3, CON-52.3): a step `released`
/// after the claim's state, when that state is still `claimed` by `item`. Otherwise, or when
/// another server takes the step first, nothing is written.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged; the failures of the store and of
/// [`StepWriter::write`].
pub async fn release_name(
    writer: &StepWriter<'_>,
    claim: &ClaimName,
    item: &Identifier,
) -> Result<(), Failure> {
    let last = end_of(writer.store, claim.sequence()).await?;
    let Some(state) = state_of(writer.store, last.clone()).await? else {
        return Ok(());
    };
    if claim_state_of(&state)? != ClaimState::Claimed(item.clone()) {
        return Ok(());
    }
    let step = NewStep {
        holding: StepHolding::State(claim_body(&ClaimState::Released)?),
        record_id: None,
        claim: None,
    };
    writer.write(claim.sequence(), last.as_ref(), step).await?;
    Ok(())
}
