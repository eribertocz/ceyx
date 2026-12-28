//! The body of a state step, read strictly as the contract the library expects (CON-37.2,
//! CON-37.3).

use std::borrow::Cow;
use std::sync::Arc;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    canonical_bytes, read_document, read_document_tree,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{StepBody, read_entry_state, write_entry_state};
use ceyx_text::normalization::is_nfc;

use super::packed::PackedEntry;

/// The one version of each body this server reads.
pub(crate) const BODY_VERSION: &str = "1.0.0";

/// The most bytes of a step, which holds the body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The body of a state as the index keeps it (CON-54.3), whole, in little memory (STO-5.7). A
/// clone shares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredBody {
    /// The contract it is of.
    pub contract: Cow<'static, str>,
    /// What it holds.
    form: Form,
}

/// How a body is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Form {
    /// The state of an entry, packed.
    Entry(Arc<PackedEntry>),
    /// Another body, as it was read.
    Other(Arc<StepBody>),
}

impl StoredBody {
    /// `body` as the index keeps it: a `ceyx.entry_state` is read strictly and packed, any other
    /// is kept as it is and read by its owner.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a `ceyx.entry_state` does not read (CON-37.3).
    pub(crate) fn of(body: StepBody) -> Result<Self, Failure> {
        if body.contract != ContractName::EntryState.as_str() {
            return Ok(Self::other(body));
        }
        let (read, canonical) = read_body(body, ContractName::EntryState)?;
        let document = read_entry_state(&read).map_err(|_| corrupt())?;
        // Its canonical bytes are written once, here, and its identity is taken from them.
        let identity = ceyx_crypto::sha256(&canonical);
        Ok(Self::entry(Arc::new(PackedEntry::pack(
            &document, identity,
        )?)))
    }

    /// The state of an entry, packed.
    pub(super) fn entry(packed: Arc<PackedEntry>) -> Self {
        Self {
            contract: Cow::Borrowed(ContractName::EntryState.as_str()),
            form: Form::Entry(packed),
        }
    }

    /// `body`, kept as it is.
    pub(crate) fn other(body: StepBody) -> Self {
        Self {
            contract: Cow::Owned(body.contract.clone()),
            form: Form::Other(Arc::new(body)),
        }
    }

    /// The state of an entry it holds, packed, or `None` for another body.
    pub(super) fn packed(&self) -> Option<&Arc<PackedEntry>> {
        match &self.form {
            Form::Entry(packed) => Some(packed),
            Form::Other(_) => None,
        }
    }

    /// The body as a step holds it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when a packed state does not unpack, which it does.
    pub fn step_body(&self) -> Result<StepBody, Failure> {
        match &self.form {
            Form::Entry(packed) => {
                let document = packed.document()?;
                Ok(StepBody {
                    contract: ContractName::EntryState.as_str().to_owned(),
                    contract_version: document.contract_version.clone(),
                    as_read: write_entry_state(&document),
                })
            }
            Form::Other(body) => Ok(StepBody::clone(body)),
        }
    }

    /// The bytes it takes besides itself, counted for the memory of the index (STO-12.22).
    pub(super) fn bytes(&self) -> usize {
        match &self.form {
            Form::Entry(packed) => std::mem::size_of::<PackedEntry>() + packed.bytes(),
            Form::Other(body) => {
                std::mem::size_of::<StepBody>()
                    + self.contract.len()
                    + body.contract.capacity()
                    + body.contract_version.capacity()
                    + node_bytes(&body.as_read)
            }
        }
    }
}

/// The bytes `node` takes besides itself, with the room its lists and texts keep.
fn node_bytes(node: &Node) -> usize {
    match node {
        Node::Boolean(_) | Node::Integer(_) | Node::Value(_) => 0,
        Node::Text(text) => text.capacity(),
        Node::List(items) => {
            items.capacity() * std::mem::size_of::<Node>()
                + items.iter().map(node_bytes).sum::<usize>()
        }
        Node::Object(members) => {
            members.capacity() * std::mem::size_of::<(String, Node)>()
                + members
                    .iter()
                    .map(|(name, value)| name.capacity() + node_bytes(value))
                    .sum::<usize>()
        }
    }
}

/// `body` read strictly as a `contract` of [`BODY_VERSION`], from the tree the step or the
/// snapshot part that held it gave when it was read strictly, and its canonical bytes.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the body is of another contract or version, has a value of Accipiter out
/// of its place, or is larger than a step (CON-37.3, CON-37.6).
pub(crate) fn read_body(
    body: StepBody,
    contract: ContractName,
) -> Result<(ReadDocument, Vec<u8>), Failure> {
    if body.contract != contract.as_str() {
        return Err(corrupt());
    }
    let versions = [body_version()?];
    let read = read_document_tree(body.as_read, contract, &versions).map_err(|_| corrupt())?;
    let canonical = canonical_bytes(read.tree());
    if u64::try_from(canonical.len()).map_or(true, |bytes| bytes > MOST_STEP_BYTES) {
        return Err(corrupt());
    }
    Ok((read, canonical))
}

/// [`BODY_VERSION`], read.
fn body_version() -> Result<ContractVersion, Failure> {
    ContractVersion::parse(BODY_VERSION).ok_or_else(Failure::internal)
}

/// `bytes` read strictly as a `contract` of [`BODY_VERSION`] of at most `bytes_at_most` bytes
/// and depth `depth`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when they do not read so (CON-37.3).
pub(crate) fn read_strict(
    bytes: &[u8],
    contract: ContractName,
    bytes_at_most: u64,
    depth: u32,
) -> Result<ReadDocument, Failure> {
    let versions = [body_version()?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes_at_most).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(depth).ok_or_else(Failure::internal)?,
    };
    read_document(bytes, contract, &versions, limits, &is_nfc).map_err(|_| corrupt())
}

/// `CYX_STO_CORRUPT`: a stored object is damaged.
pub(crate) fn corrupt() -> Failure {
    Failure::new(ErrorCode::STO_CORRUPT)
}
