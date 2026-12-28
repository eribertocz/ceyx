//! Identifiers inside a document: their form and their repetition (CON-1.6).

use std::collections::BTreeSet;

use super::accepted::ReadDocument;
use super::finding::Finding;
use super::pointer::JsonPointer;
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
    ///
    /// ```
    /// use ceyx_contracts::document::Identifier;
    ///
    /// assert!(Identifier::parse("revenue_2026").is_some());
    /// assert!(Identifier::parse("2026_revenue").is_none());
    /// assert!(Identifier::parse("Revenue").is_none());
    /// ```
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
    ///
    /// ```
    /// use ceyx_contracts::document::Identifier;
    ///
    /// assert_eq!(Identifier::parse("revenue").unwrap().as_str(), "revenue");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The findings of the identifiers `items` of `document`, each a place and its text, given
/// in document order: `CYX_CON_ID_INVALID` for a text that is not an identifier, and
/// `CYX_CON_ID_REPEATED` at the later of two equal identifiers, whatever their kinds
/// (CON-1.6). The findings come in the order of `items`.
///
/// ```
/// use ceyx_contracts::document::{
///     ContractName, ContractVersion, DocumentLimits, JsonPointer, MaxDepth, MaxDocumentBytes,
///     check_identifiers, read_document,
/// };
/// use ceyx_contracts::error::ErrorCode;
///
/// let limits = DocumentLimits {
///     bytes: MaxDocumentBytes::new(1_024).unwrap(),
///     depth: MaxDepth::new(8).unwrap(),
/// };
/// let versions = [ContractVersion::parse("1.0.0").unwrap()];
/// let bytes = br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#;
/// let document = read_document(bytes, ContractName::Folder, &versions, limits, &|_| true).unwrap();
/// let root = JsonPointer::root();
/// let items = [(root.property("a"), "sales"), (root.property("b"), "Sales"), (root.property("c"), "sales")];
/// let findings = check_identifiers(&document, &items);
/// assert_eq!(findings[0].code(), ErrorCode::CON_ID_INVALID);
/// assert_eq!(findings[0].place().as_str(), "/b");
/// assert_eq!(findings[1].code(), ErrorCode::CON_ID_REPEATED);
/// assert_eq!(findings[1].place().as_str(), "/c");
/// ```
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
