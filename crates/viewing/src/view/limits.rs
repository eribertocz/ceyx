//! The limits of a view state (CON-8.18).

use ceyx_contracts::document::{
    DocumentPosition, Finding, Findings, Identifier, JsonPointer, LimitBreach, LimitName, Node,
    Rejection, canonical_bytes,
};
use ceyx_contracts::error::ErrorCode;
use ceyx_contracts::generated::{ViewStateDocument, write_view_state};

use super::node::{items, member, members};

/// The most bytes of its canonical form.
const MOST_BYTES: usize = 64 * 1_024;
/// Its greatest depth.
const MOST_DEPTH: usize = 8;
/// The most values of a filter or of a selection.
const MOST_VALUES: usize = 1_000;
/// The most selections.
const MOST_SELECTIONS: usize = 20;
/// The most steps of a drill, and of what the drill that opened a tab passed.
const MOST_STEPS: usize = 12;
/// The most expanded nodes of a panel.
const MOST_NODES: usize = 500;
/// The most characters of a text.
const MOST_CHARACTERS: usize = 500;

/// A limit that is passed: where, its name, its value and the code that says it.
struct Passed(JsonPointer, &'static str, usize, ErrorCode);

/// Checks `view`, which its schema accepted and which is at `place` of the document that holds it:
/// the first limit passed, in the order of its canonical form, is the refusal.
///
/// # Errors
///
/// `CYX_VIEW_TOO_LARGE`, or `CYX_VIEW_SELECTION_TOO_LARGE` for the values of a selection, with the
/// limit in `accepted`.
pub fn check_view_limits(view: &ViewStateDocument, place: &JsonPointer) -> Result<(), Rejection> {
    let node = write_view_state(view);
    let is_large = canonical_bytes(&node).len() > MOST_BYTES;
    let whole = if is_large {
        Some((LimitName::DocumentBytes, MOST_BYTES))
    } else {
        (depth(&node) > MOST_DEPTH).then_some((LimitName::Depth, MOST_DEPTH))
    };
    if let Some((name, most)) = whole {
        return refusal(place.clone(), name, most, ErrorCode::VIEW_TOO_LARGE);
    }
    match first_passed(&node, place, false) {
        None => Ok(()),
        Some(Passed(place, name, most, code)) => match Identifier::parse(name) {
            Some(name) => refusal(place, LimitName::Field(name), most, code),
            None => Ok(()),
        },
    }
}

/// The refusal of the limit `name`, of `most`, at `place`.
fn refusal(
    place: JsonPointer,
    name: LimitName,
    most: usize,
    code: ErrorCode,
) -> Result<(), Rejection> {
    let breach = LimitBreach::new(name, u64::try_from(most).unwrap_or(u64::MAX));
    let finding = Finding::over_limit(place, DocumentPosition::START, breach).with_code(code);
    Rejection::new(Findings::new([finding])).map_or(Ok(()), Err)
}

/// The depth of `node`: 1 for a value alone.
fn depth(node: &Node) -> usize {
    let below = match node {
        Node::Object(members) => members.iter().map(|(_, value)| depth(value)).max(),
        Node::List(items) => items.iter().map(depth).max(),
        _ => return 0,
    };
    1 + below.unwrap_or_default()
}

/// The first limit that `node`, at `place`, passes; `in_selection` says whether it is part of a
/// selection.
fn first_passed(node: &Node, place: &JsonPointer, in_selection: bool) -> Option<Passed> {
    match node {
        Node::Text(text) if text.chars().count() > MOST_CHARACTERS => Some(Passed(
            place.clone(),
            "text_length",
            MOST_CHARACTERS,
            ErrorCode::VIEW_TOO_LARGE,
        )),
        Node::List(entries) => entries
            .iter()
            .enumerate()
            .find_map(|(index, entry)| first_passed(entry, &place.index(index), in_selection)),
        Node::Object(_) => {
            let mut sorted: Vec<&(String, Node)> = members(node).iter().collect();
            sorted.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));
            sorted.into_iter().find_map(|(name, value)| {
                let place = place.property(name);
                let in_selection = in_selection || name == "selections";
                count_passed(node, name, &place, in_selection)
                    .or_else(|| first_passed(value, &place, in_selection))
            })
        }
        _ => None,
    }
}

/// The limit on the count of the list `name` of `node`, when it is passed.
fn count_passed(
    node: &Node,
    name: &str,
    place: &JsonPointer,
    in_selection: bool,
) -> Option<Passed> {
    member(node, name)?;
    let of_values = if in_selection {
        ErrorCode::VIEW_SELECTION_TOO_LARGE
    } else {
        ErrorCode::VIEW_TOO_LARGE
    };
    let (limit, most, code) = match name {
        "values" | "all_except" => ("values_items", MOST_VALUES, of_values),
        "selections" => (
            "selections_items",
            MOST_SELECTIONS,
            ErrorCode::VIEW_TOO_LARGE,
        ),
        "path" => ("path_items", MOST_STEPS, ErrorCode::VIEW_TOO_LARGE),
        "nodes" => ("nodes_items", MOST_NODES, ErrorCode::VIEW_TOO_LARGE),
        _ => return None,
    };
    (items(node, name).len() > most).then(|| Passed(place.clone(), limit, most, code))
}
