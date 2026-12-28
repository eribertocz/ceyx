//! The positions of the values of a document, to order findings (CON-1.19).

use super::accipiter_value::AccipiterValue;
use super::finding::DocumentPosition;
use super::pointer::{JsonPointer, Step};
use super::tree::Node;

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
    /// The shape of the tree `tree`, whose values are ranked in document order from 0, the root.
    pub(super) fn of(tree: &Node) -> Self {
        Self::of_node(tree, 0)
    }

    /// The shape of `node`, whose rank is `rank`.
    fn of_node(node: &Node, rank: u64) -> Self {
        match node {
            Node::Boolean(_) | Node::Integer(_) | Node::Text(_) => Self::nothing(rank),
            Node::List(items) => Self::list(rank, items, Self::of_node),
            Node::Object(properties) => Self::object(rank, properties, Self::of_node),
            Node::Value(value) => Self::of_value(value, rank),
        }
    }

    /// The shape of the value of Accipiter `value`, whose rank is `rank`.
    fn of_value(value: &AccipiterValue, rank: u64) -> Self {
        match value {
            AccipiterValue::Null
            | AccipiterValue::Boolean(_)
            | AccipiterValue::Number(_)
            | AccipiterValue::Text(_) => Self::nothing(rank),
            AccipiterValue::List(items) => Self::list(rank, items, Self::of_value),
            AccipiterValue::Object(properties) => Self::object(rank, properties, Self::of_value),
        }
    }

    /// The shape of a scalar whose rank is `rank`.
    const fn nothing(rank: u64) -> Self {
        Self {
            rank,
            last: rank,
            inside: Inside::Nothing,
        }
    }

    /// The shape of the list of `items`, whose rank is `rank`; `of` gives that of an item.
    fn list<T>(rank: u64, items: &[T], of: fn(&T, u64) -> Self) -> Self {
        let mut last = rank;
        let shapes = items.iter().map(|item| {
            let shape = of(item, last.saturating_add(1));
            last = shape.last;
            shape
        });
        let inside = Inside::List(shapes.collect());
        Self { rank, last, inside }
    }

    /// The shape of the object of `properties`, whose rank is `rank`; `of` gives that of a value.
    fn object<T>(rank: u64, properties: &[(String, T)], of: fn(&T, u64) -> Self) -> Self {
        let mut last = rank;
        let shapes = properties.iter().map(|(name, value)| {
            let shape = of(value, last.saturating_add(1));
            last = shape.last;
            (name.clone(), shape)
        });
        let inside = Inside::Object(shapes.collect());
        Self { rank, last, inside }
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
