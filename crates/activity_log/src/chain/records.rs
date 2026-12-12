//! The day of a write, the name of its chain and the records the writer builds itself
//! (STO-2.3, STO-8.6, CON-15.7, CON-15.11).

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier};
use ceyx_contracts::document::{DocumentIdentity, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOn, ActivityRecordActedOnKind, ActivityRecordActing,
    ActivityRecordActingKind, ActivityRecordContract, ActivityRecordDocument, ActivityRecordDoor,
    ActivityRecordOutcome, Identity, Instant, Uuid, write_activity_record,
};
use ceyx_crypto::sha256;
use ceyx_storage::sequence::{SequenceName, StepWriter};

use super::group::fits_alone;

/// The one version of `ceyx.activity_record` this writer writes (CON-15.7).
const RECORD_VERSION: &str = "1.0.0";

/// The characters of a UTC day at the start of an instant: `YYYY-MM-DD`.
const DAY_LENGTH: usize = 10;

/// A UTC day, `YYYY-MM-DD`. Its order is the order of the days.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Day(String);

impl Day {
    /// The UTC day of the wall time of `clock` (STO-2.3): the first 10 characters of its
    /// RFC 3339 form.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the clock is outside the years 0000 to 9999.
    pub(super) fn of(clock: &dyn Clock) -> Result<Self, Failure> {
        let instant = clock.wall_time().rfc3339().ok_or_else(Failure::internal)?;
        let day = instant.get(..DAY_LENGTH).ok_or_else(Failure::internal)?;
        Ok(Self(day.to_owned()))
    }

    /// The chain of `server` on this day: `activity/<day>/<server>`, the server hyphenated in
    /// lower case (STO-2.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
    pub(super) fn chain_of(&self, server: &Uuid) -> Result<SequenceName, Failure> {
        let server = server.as_str().to_ascii_lowercase();
        SequenceName::new(&format!("activity/{}/{server}", self.0))
    }
}

/// The identity of `record` (CON-1.5): the SHA-256 of its canonical bytes.
///
/// # Errors
///
/// [`Failure::internal`] when the identity does not have its form, which CON-1.5 excludes.
pub(super) fn identity_of(record: &ActivityRecordDocument) -> Result<Identity, Failure> {
    identity_of_bytes(&canonical_bytes(&write_activity_record(record)))
}

/// The identity of the canonical bytes `bytes` of a record (CON-1.5).
///
/// # Errors
///
/// [`Failure::internal`] when the identity does not have its form, which CON-1.5 excludes.
pub(super) fn identity_of_bytes(bytes: &[u8]) -> Result<Identity, Failure> {
    Identity::parse(DocumentIdentity::of(bytes, &sha256).as_str()).ok_or_else(Failure::internal)
}

/// Whether `record` may be given to the writer: without `previous`, and of an act that is not
/// one of the records of a chain or of the digests (STO-8.6, CON-15.11, CON-15.12).
fn is_given(record: &ActivityRecordDocument) -> bool {
    let chain_act = matches!(
        record.act,
        ActivityRecordAct::ChainOpened
            | ActivityRecordAct::ChainClosed
            | ActivityRecordAct::DayClosed
    );
    record.previous.is_none() && !chain_act
}

/// The record `chain_opened` of `chain`, naming `previous`, the last record of the server's
/// previous chain (CON-15.11).
///
/// # Errors
///
/// [`Failure::internal`] when the clock or the randomness fail.
pub(super) fn chain_opened(
    steps: &StepWriter<'_>,
    chain: &SequenceName,
    previous: Option<Identity>,
) -> Result<ActivityRecordDocument, Failure> {
    let mut record = system_record(steps, chain, ActivityRecordAct::ChainOpened)?;
    record.previous = previous;
    Ok(record)
}

/// The record `chain_closed` of `chain`, after `previous`, the last record of the chain, with
/// `count` records before it (CON-15.11).
///
/// # Errors
///
/// [`Failure::internal`] when the clock or the randomness fail, or `count` is not a safe
/// integer.
pub(super) fn chain_closed(
    steps: &StepWriter<'_>,
    chain: &SequenceName,
    previous: Identity,
    count: usize,
) -> Result<ActivityRecordDocument, Failure> {
    let mut record = system_record(steps, chain, ActivityRecordAct::ChainClosed)?;
    record.previous = Some(previous);
    record.count = Some(
        i64::try_from(count)
            .ok()
            .and_then(SafeInteger::new)
            .ok_or_else(Failure::internal)?,
    );
    Ok(record)
}

/// A record `act` of the server of `steps` on `chain`, done, without `previous` or `count`
/// (CON-15.7).
fn system_record(
    steps: &StepWriter<'_>,
    chain: &SequenceName,
    act: ActivityRecordAct,
) -> Result<ActivityRecordDocument, Failure> {
    Ok(ActivityRecordDocument {
        act,
        actor: ActivityRecordActing {
            command: None,
            kind: ActivityRecordActingKind::System,
            person: None,
            server: Some(steps.server.clone()),
        },
        after: None,
        at: instant(steps.clock)?,
        before: None,
        chains: None,
        contract: ActivityRecordContract::CeyxActivityRecord,
        contract_version: RECORD_VERSION.to_owned(),
        count: None,
        door: ActivityRecordDoor::Server,
        error: None,
        object: Some(ActivityRecordActedOn {
            id: Some(chain.as_str().to_owned()),
            kind: ActivityRecordActedOnKind::Log,
            person: None,
            version: None,
        }),
        outcome: ActivityRecordOutcome::Done,
        previous: None,
        program: None,
        receipts: None,
        record_id: identifier(steps.clock, steps.randomness)?,
        request_id: identifier(steps.clock, steps.randomness)?,
        signature: None,
    })
}

/// The wall time of `clock`, written as CON-1.12 says.
fn instant(clock: &dyn Clock) -> Result<Instant, Failure> {
    clock
        .wall_time()
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)
}

/// A new identifier from the ports, as a `uuid` of the contracts.
fn identifier(clock: &dyn Clock, randomness: &dyn Randomness) -> Result<Uuid, Failure> {
    let identifier = new_identifier(clock, randomness)?;
    Uuid::parse(&identifier.hyphenated().to_string()).ok_or_else(Failure::internal)
}

/// Checks the records given (STO-8.6): none has `previous`, none is a record act of a chain
/// or of the digests, and each fits in a group alone.
///
/// # Errors
///
/// [`Failure::internal`] otherwise, a defect of the caller.
pub(super) fn check_given(records: &[ActivityRecordDocument]) -> Result<(), Failure> {
    let placeholder = Identity::parse(PLACEHOLDER_IDENTITY).ok_or_else(Failure::internal)?;
    let all_given = records
        .iter()
        .all(|record| is_given(record) && fits_alone(record, &placeholder));
    all_given.then_some(()).ok_or_else(Failure::internal)
}

/// An identity of the length of every identity, to measure a record that names one.
const PLACEHOLDER_IDENTITY: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000000";
