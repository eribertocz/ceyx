//! Where a place of a version is in what a person receives of it: a place that a JSON Pointer names
//! by position moves when something before it went, and the position would tell it (PRI-8).

use ceyx_contracts::document::{JsonPointer, Node};

use crate::tree::{member, text};

/// Where a place of a version is in the version as it is received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Located {
    /// There, at this pointer.
    At(String),
    /// The version has no such place; its pointer, as far as the version goes, is this one.
    Missing(String),
    /// It is part of what is not received.
    Gone,
}

/// Where the place `pointer` of `stored` is in `received`, the same document as a person receives
/// it.
pub(crate) fn locate(stored: &Node, received: &Node, pointer: &str) -> Located {
    let mut place = JsonPointer::root();
    let (mut stored, mut received) = (Some(stored), Some(received));
    for step in pointer.split('/').skip(1) {
        let step = step.replace("~1", "/").replace("~0", "~");
        let (Some(from), Some(to)) = (stored, received) else {
            place = place.property(&step);
            continue;
        };
        let at = step.parse::<usize>().ok();
        match (from, to, at) {
            (Node::List(from), Node::List(to), Some(at)) if at < from.len() => {
                let Some(moved) = position(from, to, at) else {
                    return Located::Gone;
                };
                place = place.index(moved);
                (stored, received) = (from.get(at), to.get(moved));
            }
            _ => {
                place = place.property(&step);
                (stored, received) = (member(from, &step), member(to, &step));
                if stored.is_some() && received.is_none() {
                    return Located::Gone;
                }
            }
        }
    }
    let place = place.as_str().to_owned();
    if stored.is_some() {
        Located::At(place)
    } else {
        Located::Missing(place)
    }
}

/// What tells an item of a list from the others: its `id`, or what it places.
fn key(node: &Node) -> Option<&str> {
    let group = member(node, "tab_group");
    text(node, "id")
        .or_else(|| text(node, "panel"))
        .or_else(|| text(node, "tab"))
        .or_else(|| text(group?, "id"))
}

/// The position in `to` of the item at `at` of `from`, `None` when it went.
fn position(from: &[Node], to: &[Node], at: usize) -> Option<usize> {
    if from.len() == to.len() {
        return Some(at);
    }
    let item = from.get(at)?;
    let same = |other: &Node| match key(item) {
        Some(name) => key(other) == Some(name),
        None => other == item,
    };
    let before = from.get(..at)?.iter().filter(|other| same(other)).count();
    let mut positions = to.iter().enumerate().filter(|(_, other)| same(other));
    positions.nth(before).map(|(position, _)| position)
}
