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
///
/// ```
/// use ceyx_contracts::document::{DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object};
///
/// let limits = DocumentLimits {
///     bytes: MaxDocumentBytes::new(1_024).unwrap(),
///     depth: MaxDepth::new(8).unwrap(),
/// };
/// let object = read_json_object(br#"{"sub":"person-1"}"#, limits).unwrap();
/// assert_eq!(object, Node::Object(vec![("sub".to_owned(), Node::Text("person-1".to_owned()))]));
/// assert!(read_json_object(br#"{"sub":null}"#, limits).is_err());
/// assert!(read_json_object(b"[]", limits).is_err());
/// ```
pub fn read_json_object(bytes: &[u8], limits: DocumentLimits) -> Result<Node, Rejection> {
    let raw = read_object(bytes, limits)?;
    if !matches!(raw.kind, RawKind::Object(_)) {
        return Err(stop(ErrorCode::CON_VALUE_INVALID));
    }
    convert(raw, &JsonPointer::root(), &|_| true).map_err(Refusal::into_rejection)
}
