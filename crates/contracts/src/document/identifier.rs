//! Identifiers inside a document: their form and their repetition (CON-1.6).

use std::collections::BTreeSet;

use super::finding::Finding;
use super::pointer::JsonPointer;
use super::read::ReadDocument;
use crate::error::ErrorCode;

/// The fewest characters of an identifier.
const SHORTEST: usize = 2;
/// The most characters of an identifier.
const LONGEST: usize = 64;

/// An identifier: 2 to 64 characters of `a` to `z`, `0` to `9` and `_`, starting with a letter
/// (CON-1.6).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Identifier(String);

impl Identifier {
    /// The identifier `text`, or `None` when it does not have the form of CON-1.6.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let starts_with_letter = text
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase());
        let allowed = text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_');
        let length = (SHORTEST..=LONGEST).contains(&text.len());
        (starts_with_letter && allowed && length).then(|| Self(text.to_owned()))
    }

    /// The text of the identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The findings of the identifiers `items` of `document`, each a place and its text, given
/// in document order: `CYX_CON_ID_INVALID` for a text that is not an identifier, and
/// `CYX_CON_ID_REPEATED` at the later of two equal identifiers, whatever their kinds
/// (CON-1.6). The findings come in the order of `items`.
#[must_use]
pub fn check_identifiers(document: &ReadDocument, items: &[(JsonPointer, &str)]) -> Vec<Finding> {
    let mut seen = BTreeSet::new();
    items
        .iter()
        .filter_map(|(place, text)| {
            let code = match Identifier::parse(text) {
                None => ErrorCode::CON_ID_INVALID,
                Some(identifier) => {
                    if seen.insert(identifier) {
                        return None;
                    }
                    ErrorCode::CON_ID_REPEATED
                }
            };
            let position = document.position_of(place);
            Some(Finding::new(code, place.clone(), position, Vec::new()))
        })
        .collect()
}
