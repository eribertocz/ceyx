//! The record of an act, built from what its module gave and checked against the limits of a
//! record (CON-15.7, CON-15.14).

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAfter, ActivityRecordBefore, ActivityRecordContract, ActivityRecordDocument,
    ActivityRecordOutcome, Identity, write_activity_record,
};

use super::act::Act;
use crate::chain::records::{identifier, instant};

/// The one version of `ceyx.activity_record` written (CON-15.7).
const RECORD_VERSION: &str = "1.0.0";

/// The most canonical bytes of a record: 16 KiB (CON-15.14).
const MOST_RECORD_BYTES: usize = 16 * 1_024;

/// The most canonical bytes of `before` and of `after`: 4 KiB each (CON-15.14).
const MOST_CHANGE_BYTES: usize = 4 * 1_024;

/// The longest error code a record holds (CON-15.7).
const LONGEST_ERROR: usize = 64;

/// An identity of the length of every identity, to measure a record once it names the one
/// before it.
const PLACEHOLDER_IDENTITY: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// How a record ends, as stored (CON-15.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stored<'a> {
    /// Recorded before the act's item step (CON-15.4).
    Attempted,
    /// Done.
    Done,
    /// Refused, with the code of the refusal.
    Refused(&'a Failure),
    /// Failed, with the code of the failure.
    Failed(&'a Failure),
}

/// The record of `act` with the outcome `stored`, its `record_id` and `at` from the ports, and
/// no `previous`: the chain writer gives it (STO-8.6).
///
/// # Errors
///
/// [`Failure::internal`] when the ports fail, or when the record passes a limit of CON-15.14:
/// `before` or `after` over 4 KiB, or the record over 16 KiB, a defect of the caller.
pub(crate) fn record_of(
    act: &Act,
    stored: Stored<'_>,
    clock: &dyn Clock,
    randomness: &dyn Randomness,
) -> Result<ActivityRecordDocument, Failure> {
    let (outcome, error) = match stored {
        Stored::Attempted => (ActivityRecordOutcome::Attempted, None),
        Stored::Done => (ActivityRecordOutcome::Done, None),
        Stored::Refused(failure) => (ActivityRecordOutcome::Refused, Some(code_of(failure)?)),
        Stored::Failed(failure) => (ActivityRecordOutcome::Failed, Some(code_of(failure)?)),
    };
    let (door, program) = act.door.fields();
    let record = ActivityRecordDocument {
        act: act.act.act(),
        actor: act.actor.acting(),
        after: change_of(act.change.after.as_ref())?.map(|as_read| ActivityRecordAfter { as_read }),
        at: instant(clock)?,
        before: change_of(act.change.before.as_ref())?
            .map(|as_read| ActivityRecordBefore { as_read }),
        chains: None,
        contract: ActivityRecordContract::CeyxActivityRecord,
        contract_version: RECORD_VERSION.to_owned(),
        count: None,
        door,
        error,
        object: act.object.as_ref().map(super::act::ActedOn::object),
        outcome,
        previous: None,
        program,
        receipts: None,
        record_id: identifier(clock, randomness)?,
        request_id: act.request_id.clone(),
        signature: None,
    };
    within_limit(&record)?;
    Ok(record)
}

/// The code of `failure`, as a record holds it.
fn code_of(failure: &Failure) -> Result<String, Failure> {
    let code = failure.code_text();
    (code.len() <= LONGEST_ERROR)
        .then(|| code.to_owned())
        .ok_or_else(Failure::internal)
}

/// `node` when it is within 4 KiB.
fn change_of(node: Option<&Node>) -> Result<Option<Node>, Failure> {
    match node {
        None => Ok(None),
        Some(node) if canonical_bytes(node).len() <= MOST_CHANGE_BYTES => Ok(Some(node.clone())),
        Some(_) => Err(Failure::internal()),
    }
}

/// Checks that `record`, once it names the record before it, is within 16 KiB.
///
/// # Errors
///
/// [`Failure::internal`] otherwise.
pub(crate) fn within_limit(record: &ActivityRecordDocument) -> Result<(), Failure> {
    let mut named = record.clone();
    named.previous = Some(Identity::parse(PLACEHOLDER_IDENTITY).ok_or_else(Failure::internal)?);
    let size = canonical_bytes(&write_activity_record(&named)).len();
    (size <= MOST_RECORD_BYTES)
        .then_some(())
        .ok_or_else(Failure::internal)
}
