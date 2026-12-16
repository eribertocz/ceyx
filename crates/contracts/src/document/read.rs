//! Strict reading of a document, the part that does not depend on a contract's schema
//! (CON-1.2, CON-1.9, CON-1.12, CON-1.13, CON-1.19, CON-1.21), which accepts the values of
//! Accipiter at the places the schema marks (CON-1.27).

use super::accipiter_value::{AccipiterValue, Cursor, MarkedPlaces};
use super::contract_name::{ContractName, ContractVersion};
use super::finding::{AcceptedValue, DocumentPosition, Finding, LimitBreach, LimitName};
use super::findings::Rejection;
use super::limits::DocumentLimits;
use super::parse::{ParseFailure, Raw, RawKind, RawNumber, parse};
use super::pointer::JsonPointer;
use super::shape::Shape;
use super::tree::Node;
use crate::error::ErrorCode;

/// The name of the property that names the contract.
const CONTRACT: &str = "contract";
/// The name of the property that names the version of the contract.
const CONTRACT_VERSION: &str = "contract_version";

/// A document strict reading accepted: its contract, its version and its tree, whose root is
/// an object.
#[derive(Clone, Debug)]
pub struct ReadDocument {
    /// The contract, the one the reading expected.
    contract: ContractName,
    /// The version, one of the supported ones.
    version: ContractVersion,
    /// The tree, a [`Node::Object`].
    tree: Node,
    /// The positions of the values of the tree.
    shape: Shape,
}

impl ReadDocument {
    /// The contract of the document.
    /// ```
    /// use ceyx_contracts::document::*;
    /// let limits = DocumentLimits { bytes: MaxDocumentBytes::new(99).unwrap(), depth: MaxDepth::new(2).unwrap() };
    /// let document = read_document(br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#, ContractName::Folder, &[ContractVersion::parse("1.0.0").unwrap()], limits, &|_| true).unwrap();
    /// assert_eq!(document.contract(), ContractName::Folder);
    /// ```
    #[must_use]
    pub const fn contract(&self) -> ContractName {
        self.contract
    }

    /// The version of the contract.
    /// ```
    /// use ceyx_contracts::document::*;
    /// let limits = DocumentLimits { bytes: MaxDocumentBytes::new(99).unwrap(), depth: MaxDepth::new(2).unwrap() };
    /// let document = read_document(br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#, ContractName::Folder, &[ContractVersion::parse("1.0.0").unwrap()], limits, &|_| true).unwrap();
    /// assert_eq!(document.version().as_str(), "1.0.0");
    /// ```
    #[must_use]
    pub const fn version(&self) -> &ContractVersion {
        &self.version
    }

    /// The tree of the document: always a [`Node::Object`].
    /// ```
    /// use ceyx_contracts::document::*;
    /// let limits = DocumentLimits { bytes: MaxDocumentBytes::new(99).unwrap(), depth: MaxDepth::new(2).unwrap() };
    /// let document = read_document(br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#, ContractName::Folder, &[ContractVersion::parse("1.0.0").unwrap()], limits, &|_| true).unwrap();
    /// assert!(matches!(document.tree(), Node::Object(_)));
    /// ```
    #[must_use]
    pub const fn tree(&self) -> &Node {
        &self.tree
    }

    /// The position of `place` in the document, to order findings (CON-1.19).
    /// ```
    /// use ceyx_contracts::document::*;
    /// let limits = DocumentLimits { bytes: MaxDocumentBytes::new(99).unwrap(), depth: MaxDepth::new(2).unwrap() };
    /// let document = read_document(br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#, ContractName::Folder, &[ContractVersion::parse("1.0.0").unwrap()], limits, &|_| true).unwrap();
    /// assert!(document.position_of(&JsonPointer::root()) < document.position_of(&JsonPointer::root().property("contract")));
    /// ```
    #[must_use]
    pub fn position_of(&self, place: &JsonPointer) -> DocumentPosition {
        self.shape.position_of(place)
    }
}

/// Findings of a document that is refused: at least one.
pub(super) struct Refusal {
    /// The first finding, boxed to keep the refusal small.
    first: Box<Finding>,
    /// The others.
    more: Vec<Finding>,
}

impl Refusal {
    /// The refusal of the one finding `finding`.
    fn one(finding: Finding) -> Self {
        Self {
            first: Box::new(finding),
            more: Vec::new(),
        }
    }

    /// This refusal with the findings of `other` after its own.
    fn join(mut self, other: Self) -> Self {
        self.more.push(*other.first);
        self.more.extend(other.more);
        self
    }

    /// This refusal with `findings` after its own.
    fn extend(mut self, findings: Vec<Finding>) -> Self {
        self.more.extend(findings);
        self
    }

    /// Every finding, in order.
    fn into_findings(self) -> impl Iterator<Item = Finding> {
        std::iter::once(*self.first).chain(self.more)
    }

    /// Whether a finding is at `place` or inside it.
    fn touches(&self, place: &JsonPointer) -> bool {
        std::iter::once(&*self.first)
            .chain(&self.more)
            .any(|finding| finding.place().is_within(place))
    }

    /// The rejection of these findings, sorted and capped (CON-1.19).
    pub(super) fn into_rejection(self) -> Rejection {
        Rejection::of(*self.first, self.more)
    }
}

/// Reads `bytes` strictly as a document of the contract `expected`, in one of
/// `supported_versions`, within `limits`; `is_nfc` tells whether a text is in NFC.
///
/// # Errors
///
/// The rejection holds the findings: a size or depth over the limits, bytes that are not one
/// JSON value, or a repeated property name stop at once with that one finding; otherwise every
/// `null`, refused number, text not in NFC and wrong envelope is found. `null` and numbers are
/// accepted at the places the schema of `expected` marks as values of Accipiter (CON-1.27).
/// ```
/// use ceyx_contracts::document::*;
/// let limits = DocumentLimits { bytes: MaxDocumentBytes::new(99).unwrap(), depth: MaxDepth::new(2).unwrap() };
/// let document = read_document(br#"{"contract":"ceyx.folder","contract_version":"1.0.0"}"#, ContractName::Folder, &[ContractVersion::parse("1.0.0").unwrap()], limits, &|_| true).unwrap();
/// assert_eq!(document.contract(), ContractName::Folder);
/// assert!(read_document(br#"{"contract":"ceyx.panel","contract_version":"1.0.0"}"#, ContractName::Folder, &[ContractVersion::parse("1.0.0").unwrap()], limits, &|_| true).is_err());
/// ```
pub fn read_document(
    bytes: &[u8],
    expected: ContractName,
    supported_versions: &[ContractVersion],
    limits: DocumentLimits,
    is_nfc: &dyn Fn(&str) -> bool,
) -> Result<ReadDocument, Rejection> {
    let marked = crate::generated::marked_places_of(expected);
    read_marked(
        bytes,
        (expected, supported_versions),
        limits,
        is_nfc,
        marked,
    )
}

/// Reads `bytes` as [`read_document`] does, as a document of the contract and versions
/// `contract`, with the places `marked` as values of Accipiter (CON-1.27).
pub(super) fn read_marked(
    bytes: &[u8],
    contract: (ContractName, &[ContractVersion]),
    limits: DocumentLimits,
    is_nfc: &dyn Fn(&str) -> bool,
    marked: Option<&'static MarkedPlaces>,
) -> Result<ReadDocument, Rejection> {
    let (expected, supported_versions) = contract;
    let raw = read_object(bytes, limits)?;
    let RawKind::Object(properties) = &raw.kind else {
        return Err(stop(ErrorCode::CON_VALUE_INVALID));
    };
    let root = JsonPointer::root();
    let shape = Shape::of(&raw);
    let envelope = check_envelope(properties, &shape, expected, supported_versions);
    match (
        convert_within(raw, &root, is_nfc, &Cursor::of(marked)),
        envelope,
    ) {
        (Ok(tree), Ok(version)) => Ok(ReadDocument {
            contract: expected,
            version,
            tree,
            shape,
        }),
        (Ok(_), Err(refusal)) => Err(refusal.into_rejection()),
        (Err(values), Ok(_)) => Err(values.into_rejection()),
        (Err(values), Err(envelope)) => {
            // Neither envelope finding is given where its field already has one (CON-1.2).
            let kept = envelope
                .into_findings()
                .filter(|finding| !values.touches(finding.place()))
                .collect();
            Err(values.extend(kept).into_rejection())
        }
    }
}

/// The raw tree of `bytes`, after the steps that stop at their first finding: the size, JSON
/// and its depth (CON-1.2, CON-1.12, CON-1.13). Whether the root is an object is checked by
/// the caller.
pub(super) fn read_object(bytes: &[u8], limits: DocumentLimits) -> Result<Raw, Rejection> {
    let start = DocumentPosition::at(0);
    let maximum_bytes = limits.bytes.get();
    if u64::try_from(bytes.len()).map_or(true, |length| length > maximum_bytes) {
        let breach = LimitBreach::new(LimitName::DocumentBytes, maximum_bytes);
        let finding = Finding::over_limit(JsonPointer::root(), start, breach);
        return Err(Rejection::of(finding, Vec::new()));
    }
    parse(bytes, limits.depth.get()).map_err(|failure| match failure {
        ParseFailure::NotJson => stop(ErrorCode::CON_NOT_JSON),
        ParseFailure::TooDeep(place) => {
            let breach = LimitBreach::new(LimitName::Depth, u64::from(limits.depth.get()));
            Rejection::of(Finding::over_limit(place, start, breach), Vec::new())
        }
    })
}

/// The rejection of the one finding `code` at the root of the document.
pub(super) fn stop(code: ErrorCode) -> Rejection {
    let finding = Finding::new(
        code,
        JsonPointer::root(),
        DocumentPosition::at(0),
        Vec::new(),
    );
    Rejection::of(finding, Vec::new())
}

/// The tree of `raw` at `place`, or the findings of its values: `null`, numbers that are not
/// safe integers and texts not in NFC (CON-1.9, CON-1.12).
pub(super) fn convert(
    raw: Raw,
    place: &JsonPointer,
    is_nfc: &dyn Fn(&str) -> bool,
) -> Result<Node, Refusal> {
    convert_within(raw, place, is_nfc, &Cursor::default())
}

/// The tree of `raw` at `place`, whose marked places are `cursor`, or the findings of its
/// values: outside the marked places, as [`convert`]; at a marked place, the value of Accipiter,
/// with the findings of its texts not in NFC (CON-1.27).
fn convert_within(
    raw: Raw,
    place: &JsonPointer,
    is_nfc: &dyn Fn(&str) -> bool,
    cursor: &Cursor,
) -> Result<Node, Refusal> {
    if !cursor.is_empty() && cursor.is_marked() {
        return accipiter_value(raw, place, is_nfc).map(Node::Value);
    }
    let position = DocumentPosition::at(raw.rank);
    let refuse = |code| {
        Err(Refusal::one(Finding::new(
            code,
            place.clone(),
            position,
            Vec::new(),
        )))
    };
    match raw.kind {
        RawKind::Null => refuse(ErrorCode::CON_VALUE_INVALID),
        RawKind::Number(RawNumber { integer: None, .. }) => refuse(ErrorCode::CON_NUMBER_INVALID),
        RawKind::Number(RawNumber {
            integer: Some(integer),
            ..
        }) => Ok(Node::Integer(integer)),
        RawKind::Boolean(value) => Ok(Node::Boolean(value)),
        RawKind::Text(text) if is_nfc(&text) => Ok(Node::Text(text)),
        RawKind::Text(_) => refuse(ErrorCode::CON_TEXT_NOT_NORMALIZED),
        RawKind::List(items) => {
            let converted = items.into_iter().enumerate().map(|(index, item)| {
                convert_within(item, &place.index(index), is_nfc, &cursor.item())
            });
            gather(converted).map(Node::List)
        }
        RawKind::Object(properties) => {
            let converted = properties.into_iter().map(|(name, value)| {
                let inside = cursor.property(&name);
                convert_within(value, &place.property(&name), is_nfc, &inside)
                    .map(|node| (name, node))
            });
            gather(converted).map(Node::Object)
        }
    }
}

/// The value of Accipiter of `raw` at `place`, or the findings of its texts not in NFC
/// (CON-1.27): `null` and every number are kept.
fn accipiter_value(
    raw: Raw,
    place: &JsonPointer,
    is_nfc: &dyn Fn(&str) -> bool,
) -> Result<AccipiterValue, Refusal> {
    match raw.kind {
        RawKind::Null => Ok(AccipiterValue::Null),
        RawKind::Boolean(value) => Ok(AccipiterValue::Boolean(value)),
        RawKind::Number(number) => Ok(AccipiterValue::Number(number.binary)),
        RawKind::Text(text) if is_nfc(&text) => Ok(AccipiterValue::Text(text)),
        RawKind::Text(_) => {
            let position = DocumentPosition::at(raw.rank);
            let code = ErrorCode::CON_TEXT_NOT_NORMALIZED;
            Err(Refusal::one(Finding::new(
                code,
                place.clone(),
                position,
                Vec::new(),
            )))
        }
        RawKind::List(items) => {
            let converted = items
                .into_iter()
                .enumerate()
                .map(|(index, item)| accipiter_value(item, &place.index(index), is_nfc));
            gather(converted).map(AccipiterValue::List)
        }
        RawKind::Object(properties) => {
            let converted = properties.into_iter().map(|(name, value)| {
                accipiter_value(value, &place.property(&name), is_nfc).map(|inner| (name, inner))
            });
            gather(converted).map(AccipiterValue::Object)
        }
    }
}

/// Every value of `results`, or every finding among them.
fn gather<T>(results: impl Iterator<Item = Result<T, Refusal>>) -> Result<Vec<T>, Refusal> {
    let mut values = Vec::new();
    let mut refusal: Option<Refusal> = None;
    for result in results {
        match result {
            Ok(value) => values.push(value),
            Err(found) => {
                refusal = Some(match refusal {
                    Some(earlier) => earlier.join(found),
                    None => found,
                });
            }
        }
    }
    refusal.map_or(Ok(values), Err)
}

/// The version of the document, or the findings of its envelope (CON-1.2, CON-1.21).
fn check_envelope(
    properties: &[(String, Raw)],
    shape: &Shape,
    expected: ContractName,
    supported_versions: &[ContractVersion],
) -> Result<ContractVersion, Refusal> {
    let text_of = |name: &str| {
        properties
            .iter()
            .find_map(|(property, value)| match &value.kind {
                RawKind::Text(text) if property == name => Some(text.as_str()),
                _ => None,
            })
    };
    let at = |name: &str, code, accepted| {
        let place = JsonPointer::root().property(name);
        let position = shape.position_of(&place);
        Refusal::one(Finding::new(code, place, position, accepted))
    };
    let contract = if text_of(CONTRACT) == Some(expected.as_str()) {
        Ok(())
    } else {
        let accepted = vec![AcceptedValue::Text(expected.as_str().to_owned())];
        Err(at(CONTRACT, ErrorCode::CON_UNKNOWN_CONTRACT, accepted))
    };
    let version_text = text_of(CONTRACT_VERSION);
    let version = supported_versions
        .iter()
        .find(|supported| Some(supported.as_str()) == version_text)
        .cloned()
        .ok_or_else(|| {
            let accepted = supported_versions
                .iter()
                .map(|supported| AcceptedValue::Text(supported.as_str().to_owned()))
                .collect();
            at(
                CONTRACT_VERSION,
                ErrorCode::CON_VERSION_UNSUPPORTED,
                accepted,
            )
        });
    match (contract, version) {
        (Ok(()), Ok(version)) => Ok(version),
        (Err(refusal), Ok(_)) | (Ok(()), Err(refusal)) => Err(refusal),
        (Err(contract), Err(version)) => Err(contract.join(version)),
    }
}
