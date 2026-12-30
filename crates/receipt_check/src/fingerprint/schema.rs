//! The columns in the fingerprint, and the fingerprint.

use std::fmt::Write as _;

use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementType,
};
use ceyx_crypto::sha256;

use super::encoding::length;
use super::form::WIDE_BITS;
use super::rows::RowSum;

/// What the fingerprint starts with: the name of its algorithm.
const PREFIX: &str = "acc-fp1:";

/// The most integers of 128 bits whose sign is tried, as Accipiter does (RCP-6.3a).
const MOST_UNKNOWN_SIGNS: usize = 8;

/// Whether the columns say if an integer of 128 bits has a sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Signs {
    /// They do: a result in `json`.
    Known,
    /// They do not: an Arrow stream has one type for both (Menura EXE-3.1).
    Unknown,
}

/// The fingerprints that the result of `columns` whose rows add up to `sum` can have: one, or one
/// for each way of giving a sign to its integers of 128 bits when the `signs` are not known. The
/// bytes of a row are the same with a sign or without, so only the columns are hashed again. `None`
/// when a name is too long, or the signs are too many to try.
pub(crate) fn fingerprints(
    columns: &[ResultColumn],
    signs: Signs,
    sum: &RowSum,
) -> Option<Vec<String>> {
    let unknown = match signs {
        Signs::Known => 0,
        Signs::Unknown => columns
            .iter()
            .filter(|column| is_wide(&column.form))
            .count(),
    };
    if unknown > MOST_UNKNOWN_SIGNS {
        return None;
    }
    let rows = sum.bytes();
    (0..1_u32 << unknown)
        .map(|way| {
            let mut columns = columns.to_vec();
            let wide = columns.iter_mut().filter(|column| is_wide(&column.form));
            for (place, column) in wide.take(unknown).enumerate() {
                *innermost(&mut column.form) = Some(way >> place & 1 == 0);
            }
            let mut bytes = columns_hash(&columns)?.to_vec();
            bytes.extend_from_slice(&rows);
            Some(written(&sha256(&bytes)))
        })
        .collect()
}

/// Whether a value of `form` is an integer of 128 bits, or a list of them.
fn is_wide(form: &PanelResultElement) -> bool {
    form.element.as_deref().map_or_else(
        || form.bits.is_some_and(|bits| bits.get() == WIDE_BITS),
        is_wide,
    )
}

/// The sign of the integers of `form`: its own, or those of the innermost element of a list.
fn innermost(form: &mut PanelResultElement) -> &mut Option<bool> {
    match form.element {
        Some(ref mut element) => innermost(element),
        None => &mut form.signed,
    }
}

/// The hash of the names, the types and the nulls of `columns`.
fn columns_hash(columns: &[ResultColumn]) -> Option<[u8; 32]> {
    let mut bytes = length(columns.len())?.to_vec();
    for column in columns {
        for text in [
            column.name.as_bytes(),
            &canonical_bytes(&type_node(&column.form)),
        ] {
            bytes.extend(length(text.len())?);
            bytes.extend_from_slice(text);
        }
        bytes.push(u8::from(column.nullable));
    }
    Some(sha256(&bytes))
}

/// The type `form` as `accipiter.result` writes it in a column.
fn type_node(form: &PanelResultElement) -> Node {
    let text = |value: &str| Node::Text(value.to_owned());
    let kind: PanelResultElementType = form.r#type;
    let precision = form.precision.as_ref().map(|precision| match precision {
        PanelResultElementPrecision::Integer(digits) => Node::Integer(*digits),
        PanelResultElementPrecision::Text(unit) => text(unit.as_str()),
    });
    let members = [
        ("bits", form.bits.map(Node::Integer)),
        ("element", form.element.as_deref().map(type_node)),
        ("precision", precision),
        ("scale", form.scale.map(Node::Integer)),
        ("signed", form.signed.map(Node::Boolean)),
        ("type", Some(text(kind.as_str()))),
        ("with_time_zone", form.with_time_zone.map(Node::Boolean)),
    ];
    let present = members
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value?)));
    Node::Object(present.collect())
}

/// The fingerprint whose hash is `hash`.
fn written(hash: &[u8]) -> String {
    let mut text = PREFIX.to_owned();
    for byte in hash {
        // Writing to a `String` never fails.
        let _ = write!(text, "{byte:02x}");
    }
    text
}
