//! Reading a JSON object that is not a contract and whose members may hold any JSON value
//! (SGN-3.6): the steps of strict reading that stop at their first finding, and nothing else.

use super::accipiter_value::{AccipiterNumber, AccipiterValue};
use super::finding::{DocumentPosition, Finding};
use super::findings::Rejection;
use super::limits::DocumentLimits;
use super::parse::{Raw, RawKind, RawNumber};
use super::pointer::JsonPointer;
use super::read::{read_object, stop};
use super::tree::Node;
use crate::error::ErrorCode;

/// Reads `bytes` as one JSON object within `limits`, for JSON that is not a contract and
/// whose members may hold any JSON value: its caller picks the members it needs by name and
/// ignores the others, whatever they hold (SGN-3.6).
///
/// It refuses what [`read_json_object`](super::read_json_object) refuses before it looks at the
/// values, with the same findings: the size and the depth (CON-1.13), JSON itself and repeated
/// property names (CON-1.2, CON-1.12) and a root that is not an object. It accepts `null` and
/// every JSON number: `null` is [`AccipiterValue::Null`] and a number that is not a safe
/// integer is [`AccipiterValue::Number`], each inside [`Node::Value`]; a safe integer stays a
/// [`Node::Integer`]. It checks no envelope, no NFC and no schema.
///
/// # Errors
///
/// The rejection holds the one finding of strict reading.
pub fn read_open_json_object(bytes: &[u8], limits: DocumentLimits) -> Result<Node, Rejection> {
    let raw = read_object(bytes, limits)?;
    if !matches!(raw.kind, RawKind::Object(_)) {
        return Err(stop(ErrorCode::CON_VALUE_INVALID));
    }
    open_node(raw, &JsonPointer::root())
}

/// The tree of `raw` at `place`, with `null` and every number accepted.
fn open_node(raw: Raw, place: &JsonPointer) -> Result<Node, Rejection> {
    match raw.kind {
        RawKind::Null => Ok(Node::Value(AccipiterValue::Null)),
        RawKind::Boolean(value) => Ok(Node::Boolean(value)),
        RawKind::Number(RawNumber {
            integer: Some(integer),
            ..
        }) => Ok(Node::Integer(integer)),
        RawKind::Number(RawNumber { binary, .. }) => AccipiterNumber::new(binary)
            .map(|number| Node::Value(AccipiterValue::Number(number)))
            .ok_or_else(|| {
                let position = DocumentPosition::at(raw.rank);
                let code = ErrorCode::CON_NUMBER_INVALID;
                Rejection::of(
                    Finding::new(code, place.clone(), position, Vec::new()),
                    Vec::new(),
                )
            }),
        RawKind::Text(text) => Ok(Node::Text(text)),
        RawKind::List(items) => items
            .into_iter()
            .enumerate()
            .map(|(index, item)| open_node(item, &place.index(index)))
            .collect::<Result<_, _>>()
            .map(Node::List),
        RawKind::Object(properties) => properties
            .into_iter()
            .map(|(name, value)| open_node(value, &place.property(&name)).map(|node| (name, node)))
            .collect::<Result<_, _>>()
            .map(Node::Object),
    }
}
