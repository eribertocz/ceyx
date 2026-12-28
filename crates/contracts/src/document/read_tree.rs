//! Reading a document that is inside another one, from the tree strict reading already gave
//! (CON-1.2): what is not of the contract of the inner document was checked with the outer one.

use super::accepted::ReadDocument;
use super::accipiter_value::{Cursor, MarkedPlaces};
use super::contract_name::{ContractName, ContractVersion};
use super::finding::{DocumentPosition, Finding};
use super::findings::Rejection;
use super::pointer::JsonPointer;
use super::read::{Refusal, check_envelope, stop};
use super::shape::Shape;
use super::tree::Node;
use crate::error::ErrorCode;

/// Reads `tree`, a value of a document that strict reading accepted, as a document of the contract
/// `expected`, in one of `supported_versions`. JSON, the numbers, the texts, the size and the depth
/// were checked when the outer document was read, and are not checked again; the root, the
/// envelope and the places of the values of Accipiter (CON-1.27) are those of `expected`, and are.
///
/// # Errors
///
/// The rejection holds the findings: a root that is not an object stops at once; otherwise the
/// first value of Accipiter out of a place `expected` marks for one, or the first marked place
/// that holds none, `CYX_CON_VALUE_INVALID`, and a wrong envelope.
/// ```
/// use ceyx_contracts::document::*;
/// let text = |text: &str| Node::Text(text.to_owned());
/// let folder = || Node::Object(vec![
///     ("contract".to_owned(), text("ceyx.folder")),
///     ("contract_version".to_owned(), text("1.0.0")),
/// ]);
/// let versions = [ContractVersion::parse("1.0.0").unwrap()];
/// let document = read_document_tree(folder(), ContractName::Folder, &versions).unwrap();
/// assert_eq!(document.contract(), ContractName::Folder);
/// assert!(read_document_tree(folder(), ContractName::Panel, &versions).is_err());
/// ```
pub fn read_document_tree(
    tree: Node,
    expected: ContractName,
    supported_versions: &[ContractVersion],
) -> Result<ReadDocument, Rejection> {
    let marked = crate::generated::marked_places_of(expected);
    read_marked_tree(tree, (expected, supported_versions), marked)
}

/// Reads `tree` as [`read_document_tree`] does, as a document of the contract and versions
/// `contract`, with the places `marked` as values of Accipiter (CON-1.27).
pub(super) fn read_marked_tree(
    tree: Node,
    contract: (ContractName, &[ContractVersion]),
    marked: Option<&'static MarkedPlaces>,
) -> Result<ReadDocument, Rejection> {
    let (expected, supported_versions) = contract;
    let Node::Object(properties) = &tree else {
        return Err(stop(ErrorCode::CON_VALUE_INVALID));
    };
    let position_of = |place: &JsonPointer| Shape::of(&tree).position_of(place);
    let envelope = check_envelope(
        &|name| {
            properties.iter().find_map(|(property, value)| match value {
                Node::Text(text) if property == name => Some(text.as_str()),
                _ => None,
            })
        },
        &|name| position_of(&JsonPointer::root().property(name)),
        expected,
        supported_versions,
    );
    let misplaced = misplaced(&tree, &Cursor::of(marked)).map(|steps| {
        let place = steps
            .iter()
            .rev()
            .fold(JsonPointer::root(), |place, step| step.after(&place));
        refusal_at(place, &position_of)
    });
    match (misplaced, envelope) {
        (None, Ok(version)) => Ok(ReadDocument::new(expected, version, tree)),
        (None, Err(refusal)) | (Some(refusal), Ok(_)) => Err(refusal.into_rejection()),
        (Some(misplaced), Err(envelope)) => Err(misplaced.join(envelope).into_rejection()),
    }
}

/// The refusal of the value at `place`, whose position `position_of` gives.
fn refusal_at(
    place: JsonPointer,
    position_of: &dyn Fn(&JsonPointer) -> DocumentPosition,
) -> Refusal {
    let position = position_of(&place);
    let code = ErrorCode::CON_VALUE_INVALID;
    Refusal::one(Finding::new(code, place, position, Vec::new()))
}

/// A step to a value inside another, borrowed from the tree.
enum Place<'tree> {
    /// A property, by its name.
    Property(&'tree str),
    /// An item of a list, by its index.
    Index(usize),
}

impl Place<'_> {
    /// The pointer `place` with this step after it.
    fn after(&self, place: &JsonPointer) -> JsonPointer {
        match self {
            Self::Property(name) => place.property(name),
            Self::Index(index) => place.index(*index),
        }
    }
}

/// The steps, from the last one to the first, to the first value of `node` that is a value of
/// Accipiter where `cursor` marks none, or none where it marks one (CON-1.27).
fn misplaced<'tree>(node: &'tree Node, cursor: &Cursor) -> Option<Vec<Place<'tree>>> {
    if cursor.is_marked() != matches!(node, Node::Value(_)) {
        return Some(Vec::new());
    }
    let (step, mut steps) = match node {
        Node::Boolean(_) | Node::Integer(_) | Node::Text(_) | Node::Value(_) => return None,
        Node::List(items) => items.iter().enumerate().find_map(|(index, item)| {
            misplaced(item, &cursor.item()).map(|steps| (Place::Index(index), steps))
        }),
        Node::Object(properties) => properties.iter().find_map(|(name, value)| {
            misplaced(value, &cursor.property(name)).map(|steps| (Place::Property(name), steps))
        }),
    }?;
    steps.push(step);
    Some(steps)
}
