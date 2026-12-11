//! Reading a JSON object that is not a contract (technology 9.2): the steps of strict reading
//! before the envelope, and nothing else.

use super::findings::Rejection;
use super::limits::DocumentLimits;
use super::parse::RawKind;
use super::pointer::JsonPointer;
use super::read::{Refusal, convert, read_object, stop};
use super::tree::Node;
use crate::error::ErrorCode;

/// Reads `bytes` as one JSON object within `limits`, for JSON that is not a contract: its
/// caller picks the members it needs by name and ignores the others (technology 9.2), as the
/// answer of the role endpoint of storage (STO-4.21).
///
/// It does what [`read_document`](super::read_document) does before the envelope, with the same
/// findings: the size and the depth (CON-1.13), JSON itself and repeated property names
/// (CON-1.2, CON-1.12), a root that is not an object, `null` anywhere (CON-1.12) and numbers
/// that are not safe integers (CON-1.9). It checks no envelope, no NFC and no schema.
///
/// # Errors
///
/// The rejection holds the findings, as strict reading gives them.
pub fn read_json_object(bytes: &[u8], limits: DocumentLimits) -> Result<Node, Rejection> {
    let raw = read_object(bytes, limits)?;
    if !matches!(raw.kind, RawKind::Object(_)) {
        return Err(stop(ErrorCode::CON_VALUE_INVALID));
    }
    convert(raw, &JsonPointer::root(), &|_| true).map_err(Refusal::into_rejection)
}
