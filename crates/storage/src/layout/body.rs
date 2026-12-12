//! The body of a step of the layout sequence, a `ceyx.layout` (CON-42.1), read and written
//! strictly.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    SafeInteger, canonical_bytes, read_document,
};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{
    LayoutContract, LayoutDocument, StepBody, StepKind, read_layout, write_layout,
};
use ceyx_text::normalization::is_nfc;

use super::KnownLayout;
use crate::sequence::Step;
use crate::store::corrupt;

/// The one version of `ceyx.layout` this server writes and reads.
const BODY_VERSION: &str = "1.0.0";

/// The number of layout 1, the only layout this version knows and writes (STO-11.15).
const LAYOUT_ONE: i64 = 1;

/// The wait of `CYX_STO_LAYOUT_NEWER`, a code that stops a start, in seconds (STO-4.16).
const LAYOUT_NEWER_WAIT: u32 = 60;

/// The most bytes of a step, and so of its body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// `bytes` read strictly as a `ceyx.layout` within the limits of a step, or `None`.
fn read_body(bytes: &[u8]) -> Option<ReadDocument> {
    let versions = [ContractVersion::parse(BODY_VERSION)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_STEP_BYTES)?,
        depth: MaxDepth::new(DEEPEST_STEP)?,
    };
    read_document(bytes, ContractName::Layout, &versions, limits, &is_nfc).ok()
}

/// `CYX_STO_LAYOUT_NEWER`: the store uses a layout this version does not know (STO-11.2), with
/// its wait (STO-4.16).
fn layout_newer() -> Failure {
    RetryAfterSeconds::new(LAYOUT_NEWER_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_LAYOUT_NEWER, wait)
    })
}

/// The `ceyx.layout` the state step `step` holds, read strictly (CON-42.1), or `None`.
fn layout_document_of(step: &Step) -> Option<LayoutDocument> {
    let document = step.document();
    if document.kind != StepKind::State {
        return None;
    }
    let body = document.body.as_ref()?;
    if body.contract != ContractName::Layout.as_str() {
        return None;
    }
    let read = read_body(&canonical_bytes(&body.as_read))?;
    read_layout(&read).ok()
}

/// The layout the state step `step` of the layout sequence names (STO-11.2, STO-11.15).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state`, or its body is of another contract or
/// fails `ceyx.layout` (CON-42.1); `CYX_STO_LAYOUT_NEWER` when it names a layout other than 1
/// (STO-11.2).
pub(super) fn layout_of(step: &Step) -> Result<KnownLayout, Failure> {
    let document = layout_document_of(step).ok_or_else(corrupt)?;
    if document.layout.get() == LAYOUT_ONE {
        Ok(KnownLayout::One)
    } else {
        Err(layout_newer())
    }
}

/// The body of step 1 of the layout sequence: a `ceyx.layout` of version 1.0.0 naming layout 1
/// (STO-11.15, CON-42.1).
///
/// # Errors
///
/// [`Failure::internal`] when the body would not read back as a `ceyx.layout`, which its
/// fields exclude.
pub(super) fn first_layout_body() -> Result<StepBody, Failure> {
    let tree = write_layout(&LayoutDocument {
        contract: LayoutContract::CeyxLayout,
        contract_version: BODY_VERSION.to_owned(),
        layout: SafeInteger::new(LAYOUT_ONE).ok_or_else(Failure::internal)?,
    });
    let read = read_body(&canonical_bytes(&tree)).ok_or_else(Failure::internal)?;
    read_layout(&read).map_err(|_| Failure::internal())?;
    Ok(StepBody {
        contract: ContractName::Layout.as_str().to_owned(),
        contract_version: BODY_VERSION.to_owned(),
        as_read: tree,
    })
}
