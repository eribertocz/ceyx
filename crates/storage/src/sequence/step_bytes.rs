//! The bytes of a new step: its fields, its checksum and its canonical form (STO-3.7,
//! CON-37.4, CON-37.6).

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier};
use ceyx_contracts::document::{SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Identity, Instant, StepClaim, StepContract, StepDocument, StepKind, StepSettles, Uuid,
    write_step,
};

use super::checked::{STEP_VERSION, check_step_bytes, checksum_of};
use super::names::{SequenceName, StepNumber};
use super::write::{NewStep, StepHolding, StepPlace};

/// A checksum that stands in place until the real one is computed: never written.
const PLACEHOLDER_CHECKSUM: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// What the act that writes a step draws from the ports and the server.
pub(super) struct Writer<'a> {
    /// The clock port, for `at` and the write identifier.
    pub(super) clock: &'a dyn Clock,
    /// The randomness port, for the write identifier.
    pub(super) randomness: &'a dyn Randomness,
    /// The feed identity of the server.
    pub(super) server: &'a Uuid,
}

/// The document and the canonical bytes of step `number` of `sequence` holding `step`
/// (CON-37.4): every field but `checksum` filled, `checksum` from their canonical bytes, then
/// the canonical bytes of the whole document.
///
/// # Errors
///
/// [`Failure::internal`] when the clock is outside the years 0000 to 9999 or a UUID version 7,
/// or when the step would not read back as a step: over 5 000 000 bytes or over a limit of
/// CON-37.6, a defect of the caller. Nothing is sent then.
pub(super) fn build_step(
    writer: &Writer<'_>,
    sequence: &SequenceName,
    number: StepNumber,
    step: NewStep,
) -> Result<(StepDocument, Vec<u8>), Failure> {
    let write_id = new_identifier(writer.clock, writer.randomness)?;
    let mut document = StepDocument {
        at: instant(writer.clock)?,
        body: None,
        checksum: identity(PLACEHOLDER_CHECKSUM)?,
        claim: step.claim.as_ref().map(claim).transpose()?,
        contract: StepContract::CeyxStep,
        contract_version: STEP_VERSION.to_owned(),
        kind: StepKind::State,
        number: integer(number)?,
        record_id: step.record_id,
        sequence: sequence.as_str().to_owned(),
        server: writer.server.clone(),
        settles: None,
        write_id: Uuid::parse(&write_id.hyphenated().to_string()).ok_or_else(Failure::internal)?,
    };
    match step.holding {
        StepHolding::State(body) => document.body = Some(body),
        StepHolding::Change(body) => {
            document.kind = StepKind::Change;
            document.body = Some(body);
        }
        StepHolding::Void(place) => {
            document.kind = StepKind::Void;
            document.settles = Some(StepSettles {
                number: integer(place.number)?,
                sequence: place.sequence.as_str().to_owned(),
            });
        }
    }
    document.checksum = identity(&checksum_of(&write_step(&document)))?;
    let bytes = canonical_bytes(&write_step(&document));
    check_step_bytes(&bytes, sequence, number).ok_or_else(Failure::internal)?;
    Ok((document, bytes))
}

/// The wall time of `clock`, written as CON-1.12 says.
fn instant(clock: &dyn Clock) -> Result<Instant, Failure> {
    clock
        .wall_time()
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)
}

/// The identity `text`.
fn identity(text: &str) -> Result<Identity, Failure> {
    Identity::parse(text).ok_or_else(Failure::internal)
}

/// The claim of a step that commits the step `place` of a name claim (STO-3.12).
fn claim(place: &StepPlace) -> Result<StepClaim, Failure> {
    Ok(StepClaim {
        number: integer(place.number)?,
        sequence: place.sequence.as_str().to_owned(),
    })
}

/// The step number `number` as an integer of a document.
///
/// # Errors
///
/// [`Failure::internal`] when it is not a safe integer, which 12 digits exclude.
fn integer(number: StepNumber) -> Result<SafeInteger, Failure> {
    i64::try_from(number.get())
        .ok()
        .and_then(SafeInteger::new)
        .ok_or_else(Failure::internal)
}
