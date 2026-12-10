//! The positions of the values of a document, to order findings (CON-1.19).

use super::finding::DocumentPosition;
use super::parse::{Raw, RawKind};
use super::pointer::{JsonPointer, Step};

/// The ranks of the values of a document, in the form of its tree.
#[derive(Clone, Debug)]
pub(super) struct Shape {
    /// The rank of the value in document order.
    rank: u64,
    /// The rank of the last value inside it.
    last: u64,
    /// The values inside it.
    inside: Inside,
}

/// The values inside one value.
#[derive(Clone, Debug)]
enum Inside {
    /// A scalar holds nothing.
    Nothing,
    /// The items of a list.
    List(Vec<Shape>),
    /// The properties of an object.
    Object(Vec<(String, Shape)>),
}

impl Shape {
    /// The shape of the raw tree `raw`.
    pub(super) fn of(raw: &Raw) -> Self {
        let inside = match &raw.kind {
            RawKind::List(items) => Inside::List(items.iter().map(Self::of).collect()),
            RawKind::Object(properties) => Inside::Object(
                properties
                    .iter()
                    .map(|(name, value)| (name.clone(), Self::of(value)))
                    .collect(),
            ),
            RawKind::Null | RawKind::Boolean(_) | RawKind::Number(_) | RawKind::Text(_) => {
                Inside::Nothing
            }
        };
        Self {
            rank: raw.rank,
            last: raw.last,
            inside,
        }
    }

    /// The position of `place`: the rank of its value, or, when it is not in the document,
    /// just after the last value inside its nearest ancestor that is.
    pub(super) fn position_of(&self, place: &JsonPointer) -> DocumentPosition {
        let mut current = self;
        for step in place.steps() {
            match current.inside_at(step) {
                Some(inside) => current = inside,
                None => return DocumentPosition::after(current.last),
            }
        }
        DocumentPosition::at(current.rank)
    }

    /// The value at `step` inside this one, if there is one. As RFC 6901 does, an index is
    /// read on an object as the property of that name, and a property name on a list as an
    /// index when it is `0` or digits without a leading zero.
    fn inside_at(&self, step: &Step) -> Option<&Self> {
        match (&self.inside, step) {
            (Inside::List(items), Step::Index(index)) => items.get(*index),
            (Inside::Object(properties), Step::Property(name)) => find(properties, name),
            (Inside::Object(properties), Step::Index(index)) => {
                find(properties, &index.to_string())
            }
            (Inside::List(items), Step::Property(name)) => {
                list_index(name).and_then(|index| items.get(index))
            }
            (Inside::Nothing, _) => None,
        }
    }
}

/// The value of the property `name` of `properties`.
fn find<'shape>(properties: &'shape [(String, Shape)], name: &str) -> Option<&'shape Shape> {
    properties
        .iter()
        .find_map(|(property, value)| (property == name).then_some(value))
}

/// The index a property name stands for on a list (RFC 6901): `0`, or digits without a
/// leading zero.
fn list_index(name: &str) -> Option<usize> {
    let digits = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit());
    let canonical = name == "0" || !name.starts_with('0');
    if digits && canonical {
        name.parse().ok()
    } else {
        None
    }
}
