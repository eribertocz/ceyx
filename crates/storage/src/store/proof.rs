//! The proof of a store (STO-4.2, STO-4.15): the part common to every store.

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier};
use ceyx_contracts::error::Failure;

use super::failures::{not_supported, unavailable};
use super::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome};

/// The size of the proof object: the 16 bytes of an identifier.
const PROOF_BYTES: u64 = 16;

/// Proves `store` (STO-4.2): creates the proof object twice (`Created`, then `Exists`), reads
/// it back, and reads a name never written (`Absent`). Nothing is deleted: cleaning removes
/// proof objects (STO-2.1). The clock of the store (STO-4.5) is the S3 client's part.
///
/// # Errors
///
/// The failure of an operation, or of the identifier; `CYX_STO_UNAVAILABLE` when a create has no
/// clear answer (STO-4.12), which says nothing of what the store does; `CYX_STO_NOT_SUPPORTED`
/// when an answer is not the expected one.
pub async fn prove_store(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
    randomness: &dyn Randomness,
) -> Result<(), Failure> {
    let identifier = new_identifier(clock, randomness)?;
    let name = ObjectName::new(&format!("proof/{}", identifier.simple()))?;
    let absent = ObjectName::new(&format!("{}-absent", name.as_str()))?;
    let body = identifier.as_bytes().to_vec();
    for answer in [CreateOutcome::Created, CreateOutcome::Exists] {
        match store.create(&name, body.clone()).await? {
            CreateOutcome::Unclear => return Err(unavailable()),
            clear => expected(clear == answer)?,
        }
    }
    expected(store.read(&name, PROOF_BYTES).await? == ReadOutcome::Found(body))?;
    expected(store.read(&absent, PROOF_BYTES).await? == ReadOutcome::Absent)
}

/// `CYX_STO_NOT_SUPPORTED` unless the answer `is_expected`.
fn expected(is_expected: bool) -> Result<(), Failure> {
    if is_expected {
        Ok(())
    } else {
        Err(not_supported())
    }
}
