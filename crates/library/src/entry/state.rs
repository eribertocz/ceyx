//! The state of an entry in storage: the sequence `entries/<id>`, whose every step holds the
//! whole `ceyx.entry_state` (CON-48.1, CON-48.2, CON-48.5).

use std::fmt::Write as _;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, DocumentLimits, Identifier, MaxDepth,
    MaxDocumentBytes, ReadDocument, SafeInteger, canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateDocument, Identity, StepBody, read_entry_state,
    write_entry_state,
};
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::sequence::{ContentName, SequenceName, Step};
use ceyx_storage::store::ObjectStore;
use ceyx_text::normalization::is_nfc;

/// The one version of `ceyx.entry_state` this server reads and writes.
pub(crate) const ENTRY_STATE_VERSION: &str = "1.0.0";

/// The most bytes of a `ceyx.entry_state` (CON-48.5).
const ENTRY_STATE_BYTES: u64 = 256_000;

/// The greatest depth of a `ceyx.entry_state` (CON-48.5).
const ENTRY_STATE_DEPTH: u32 = 8;

/// An entry as storage holds it: the last step of its sequence, its state and the identity of
/// that state, the `on` of its acts (CON-16.9, CON-48.3).
#[derive(Clone, Debug, PartialEq)]
pub struct StoredEntry {
    /// The last step of its sequence, the one an act's step follows.
    pub last: Step,
    /// Its state.
    pub state: EntryStateDocument,
    /// The identity of the body of its state (CON-48.3).
    pub identity: Identity,
}

/// The content `name` as the state names it (CON-48.2).
///
/// # Errors
///
/// [`Failure::internal`] when it has no form in the contract, which it has.
pub(crate) fn content_of(name: &ContentName) -> Result<EntryStateContentName, Failure> {
    let mut sha256 = String::with_capacity(64);
    for byte in name.digest() {
        write!(sha256, "{byte:02x}").map_err(|_| Failure::internal())?;
    }
    Ok(EntryStateContentName {
        generation: SafeInteger::new(i64::from(name.generation())).ok_or_else(Failure::internal)?,
        sha256,
    })
}

/// The sequence of the entry `id`, `entries/<id>` (STO-2.3).
///
/// # Errors
///
/// [`Failure::internal`] when the name is not a sequence name, which an `id` excludes.
pub fn entry_sequence(id: &Identifier) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("entries/{}", id.as_str()))
}

/// `CYX_STO_CORRUPT`: a stored object is damaged.
fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}

/// `bytes` read strictly as a `ceyx.entry_state` within its limits, or `None` (CON-48.5).
fn read_strict(bytes: &[u8]) -> Result<Option<ReadDocument>, Failure> {
    let versions = [ContractVersion::parse(ENTRY_STATE_VERSION).ok_or_else(Failure::internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(ENTRY_STATE_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(ENTRY_STATE_DEPTH).ok_or_else(Failure::internal)?,
    };
    Ok(read_document(bytes, ContractName::EntryState, &versions, limits, &is_nfc).ok())
}

/// The identity of `body` (CON-1.5): the identity of its canonical bytes.
///
/// # Errors
///
/// [`Failure::internal`] when the identity is not one, which it is.
pub fn identity_of(body: &StepBody) -> Result<Identity, Failure> {
    let identity = DocumentIdentity::of(&canonical_bytes(&body.as_read), &ceyx_crypto::sha256);
    Identity::parse(identity.as_str()).ok_or_else(Failure::internal)
}

/// The state the body `body` of the sequence of `id` holds.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not a `ceyx.entry_state` within its limits, or its `id` is not
/// the `id` of its sequence (CON-48.2).
pub fn state_of_body(body: &StepBody, id: &Identifier) -> Result<EntryStateDocument, Failure> {
    if body.contract != ContractName::EntryState.as_str() {
        return Err(corrupt());
    }
    let read = read_strict(&canonical_bytes(&body.as_read))?.ok_or_else(corrupt)?;
    let state = read_entry_state(&read).map_err(|_| corrupt())?;
    if state.id != *id {
        return Err(corrupt());
    }
    Ok(state)
}

/// Reads the entry `id` from storage (STO-5.4): `None` when its sequence has no state or ended
/// (CON-61.3).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step or its body is damaged; otherwise the failure of the store.
pub async fn read_entry(
    store: &dyn ObjectStore,
    id: &Identifier,
) -> Result<Option<StoredEntry>, Failure> {
    let SequenceState::Open {
        last: Some(last),
        state: Some(state),
    } = read_sequence(store, &entry_sequence(id)?).await?
    else {
        return Ok(None);
    };
    let body = state.document().body.as_ref().ok_or_else(corrupt)?;
    Ok(Some(StoredEntry {
        identity: identity_of(body)?,
        state: state_of_body(body, id)?,
        last,
    }))
}

/// The body of the step that holds `state`, whole (CON-48.1).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back within the limits of CON-48.5: the
/// contracts of the requests refuse every text and list over them first.
pub fn entry_body(state: &EntryStateDocument) -> Result<StepBody, Failure> {
    let node = write_entry_state(state);
    let reads_back =
        read_strict(&canonical_bytes(&node))?.is_some_and(|read| read_entry_state(&read).is_ok());
    if !reads_back {
        return Err(Failure::internal());
    }
    Ok(StepBody {
        contract: ContractName::EntryState.as_str().to_owned(),
        contract_version: ENTRY_STATE_VERSION.to_owned(),
        as_read: node,
    })
}
