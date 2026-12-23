//! The grants of a folder in storage: the sequence `grants/<id>`, whose every step holds the
//! whole list (CON-51).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    GrantsContract, GrantsDocument, GrantsGrantsItem, GrantsGrantsItemLevel, StepBody, read_grants,
    write_grants,
};
use ceyx_roles::{Grant, Level};
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::sequence::{SequenceName, Step};
use ceyx_storage::store::ObjectStore;
use ceyx_text::normalization::is_nfc;

/// The one version of `ceyx.grants` this server reads and writes.
const GRANTS_VERSION: &str = "1.0.0";

/// The most bytes of a `ceyx.grants` (CON-51.3).
const GRANTS_BYTES: u64 = 256_000;

/// The most grants of a folder (CON-17.11, CON-51.3).
const MOST_GRANTS: usize = 100;

/// The greatest depth of a `ceyx.grants` (CON-51.3).
const GRANTS_DEPTH: u32 = 4;

/// The grants of a folder as storage holds them (CON-51.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoredGrants {
    /// The sequence goes on: its last step, `None` before the first, and the grants of its
    /// state, none when it has no state.
    Open {
        /// The last step, the one a new step follows.
        last: Option<Step>,
        /// The step that holds the grants, `None` when it has no state.
        state: Option<Step>,
        /// The grants, in the order the act gave.
        grants: Vec<Grant>,
    },
    /// The sequence ended with `removed`: the folder is gone (CON-61.3).
    Gone,
}

/// The sequence of the grants of the folder `id`, `grants/<id>` (STO-2.3).
///
/// # Errors
///
/// [`Failure::internal`] when the name is not a sequence name, which an `id` excludes.
pub fn grants_sequence(id: &Identifier) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("grants/{}", id.as_str()))
}

/// Reads the grants of the folder `id` from storage (STO-5.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step or its body is damaged; otherwise the failure of the store.
pub async fn read_folder_grants(
    store: &dyn ObjectStore,
    id: &Identifier,
) -> Result<StoredGrants, Failure> {
    match read_sequence(store, &grants_sequence(id)?).await? {
        SequenceState::Gone { .. } => Ok(StoredGrants::Gone),
        SequenceState::Open { last, state } => Ok(StoredGrants::Open {
            last,
            grants: match &state {
                Some(step) => grants_of_body(step.document().body.as_ref().ok_or_else(corrupt)?)?,
                None => Vec::new(),
            },
            state,
        }),
    }
}

/// The grants the body `body` holds.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not a `ceyx.grants` within its limits (CON-51.3).
fn grants_of_body(body: &StepBody) -> Result<Vec<Grant>, Failure> {
    if body.contract != ContractName::Grants.as_str() {
        return Err(corrupt());
    }
    let read = read_strict(&canonical_bytes(&body.as_read))?.ok_or_else(corrupt)?;
    let document = read_grants(&read).map_err(|_| corrupt())?;
    Ok(document
        .grants
        .into_iter()
        .filter_map(|item| {
            Some(Grant {
                level: Level::from_name(item.level.as_str())?,
                group: item.group,
            })
        })
        .collect())
}

/// `bytes` read strictly as a `ceyx.grants` within its limits, or `None` when they do not read.
///
/// # Errors
///
/// [`Failure::internal`] when the limits are not limits, which they are.
fn read_strict(bytes: &[u8]) -> Result<Option<ceyx_contracts::document::ReadDocument>, Failure> {
    let versions = [ContractVersion::parse(GRANTS_VERSION).ok_or_else(Failure::internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(GRANTS_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(GRANTS_DEPTH).ok_or_else(Failure::internal)?,
    };
    Ok(read_document(bytes, ContractName::Grants, &versions, limits, &is_nfc).ok())
}

/// The body of the step of `set_grants` that holds `grants`, whole, in the order given
/// (CON-51.1, CON-51.2).
///
/// # Errors
///
/// [`Failure::internal`] for more than 100 grants, or when the body would not read back within
/// the limits of CON-51.3: the contract of the request refuses both first.
pub fn grants_body(grants: &[Grant]) -> Result<StepBody, Failure> {
    if grants.len() > MOST_GRANTS {
        return Err(Failure::internal());
    }
    let document = GrantsDocument {
        contract: GrantsContract::CeyxGrants,
        contract_version: GRANTS_VERSION.to_owned(),
        grants: grants
            .iter()
            .map(|grant| {
                Some(GrantsGrantsItem {
                    group: grant.group.clone(),
                    level: GrantsGrantsItemLevel::from_text(grant.level.name())?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(Failure::internal)?,
    };
    let node = write_grants(&document);
    if read_strict(&canonical_bytes(&node))?.is_none() {
        return Err(Failure::internal());
    }
    Ok(StepBody {
        contract: ContractName::Grants.as_str().to_owned(),
        contract_version: GRANTS_VERSION.to_owned(),
        as_read: node,
    })
}

/// `CYX_STO_CORRUPT`: a stored object is damaged.
fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}
