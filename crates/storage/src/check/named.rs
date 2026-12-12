//! The content a step names (STO-6.1, STO-11.13, CON-5.22).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::generated::{EditSnapshot, read_edit};
use ceyx_text::normalization::is_nfc;

use crate::sequence::{ContentName, Step};
use crate::store::ObjectName;

/// The one version of `ceyx.edit` this server reads.
const EDIT_VERSION: &str = "1.0.0";

/// The most bytes of a step, and so of its body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The prefix of an identity before its hexadecimal digits (CON-1.5).
const IDENTITY_PREFIX: &str = "sha256:";

/// The object of the content `step` names, or `None` when it names none. In 0.1.0 a step names
/// content only when its body is a `ceyx.edit` with `stored.snapshot` (STO-11.13, CON-5.22):
/// the object `content/<hexadecimal digits of identity>/<generation>`. A body that does not
/// read strictly as a `ceyx.edit` names nothing: its owner refuses it when it reads it.
pub(super) fn named_content(step: &Step) -> Option<ObjectName> {
    let body = step.document().body.as_ref()?;
    if body.contract != ContractName::Edit.as_str() {
        return None;
    }
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_STEP_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    let versions = [ContractVersion::parse(EDIT_VERSION)?];
    let bytes = canonical_bytes(&body.as_read);
    let read = read_document(&bytes, ContractName::Edit, &versions, limits, &is_nfc).ok()?;
    let snapshot = read_edit(&read).ok()?.stored?.snapshot?;
    content_of(&snapshot)?.object_name().ok()
}

/// The content `snapshot` names, or `None` when its identity is not a SHA-256 or its generation
/// is outside 0 to 999 999, which its contract excludes.
fn content_of(snapshot: &EditSnapshot) -> Option<ContentName> {
    let digits = snapshot.identity.as_str().strip_prefix(IDENTITY_PREFIX)?;
    let mut digest = [0_u8; 32];
    if digits.len() != digest.len() * 2 {
        return None;
    }
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    let generation = u32::try_from(snapshot.generation.get()).ok()?;
    ContentName::new(digest, generation).ok()
}
