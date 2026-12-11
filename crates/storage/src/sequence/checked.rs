//! The checks of the bytes of a step and its checksum (STO-3.7, CON-37.2, CON-37.3, CON-37.6).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentIdentity, DocumentLimits, MaxDepth, MaxDocumentBytes,
    Node, canonical_bytes, read_document,
};
use ceyx_contracts::generated::{StepDocument, StepKind, read_step};
use ceyx_crypto::sha256;
use ceyx_text::normalization::is_nfc;

use super::names::{SequenceName, StepNumber};

/// The most bytes of a step (CON-37.6).
pub(super) const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The one version of `ceyx.step` (CON-37.2).
pub(super) const STEP_VERSION: &str = "1.0.0";

/// The name of the field that holds the checksum (CON-37.2).
const CHECKSUM: &str = "checksum";

/// The document of a step whose `bytes` pass every check of CON-37.3 as step `number` of
/// `sequence`, or `None` when the step is damaged: strict reading with the limits of CON-37.6,
/// the checksum, the name, and `body` and `settles` against `kind`.
pub(super) fn check_step_bytes(
    bytes: &[u8],
    sequence: &SequenceName,
    number: StepNumber,
) -> Option<StepDocument> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_STEP_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let versions = [ContractVersion::parse(STEP_VERSION)?];
    let read = read_document(bytes, ContractName::Step, &versions, limits, &is_nfc).ok()?;
    let document = read_step(&read).ok()?;
    let agrees = checksum_of(read.tree()) == document.checksum.as_str()
        && document.sequence == sequence.as_str()
        && u64::try_from(document.number.get()).ok() == Some(number.get())
        && kind_agrees(&document);
    agrees.then_some(document)
}

/// Whether `body` and `settles` are present exactly as `kind` says (CON-37.2).
fn kind_agrees(document: &StepDocument) -> bool {
    match document.kind {
        StepKind::Void => document.body.is_none() && document.settles.is_some(),
        StepKind::State | StepKind::Change => document.body.is_some() && document.settles.is_none(),
    }
}

/// The checksum of the step whose tree is `tree`: `sha256:` and the SHA-256 of the canonical
/// bytes of the same document without `checksum` (CON-37.2).
pub(super) fn checksum_of(tree: &Node) -> String {
    let without = match tree {
        Node::Object(properties) => Node::Object(
            properties
                .iter()
                .filter(|(name, _)| name != CHECKSUM)
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    };
    DocumentIdentity::of(&canonical_bytes(&without), &sha256)
        .as_str()
        .to_owned()
}
