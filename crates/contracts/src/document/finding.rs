//! One finding of strict reading: a code of the registry, its place and what is accepted
//! (CON-1.19, CON-13.9).

use super::identifier::Identifier;
use super::pointer::JsonPointer;
use crate::error::ErrorCode;

/// A value that would have been accepted: a string, an integer or a boolean (CON-13.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcceptedValue {
    /// A text.
    Text(String),
    /// An integer.
    Integer(i64),
    /// A boolean.
    Boolean(bool),
}

/// The limit a document is over (CON-1.13): one of the two checked before a document is read
/// further, or a `maxLength` or `maxItems` of a schema (CON-1.26).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LimitName {
    /// The size of the document, in bytes.
    DocumentBytes,
    /// The depth of nested objects and lists.
    Depth,
    /// The length of a text or the number of items of a list: the name of its field followed
    /// by `_length` or `_items`; the field of an item of a list is the list.
    Field(Identifier),
}

impl LimitName {
    /// The identifier of the limit (CON-13.9): `document_bytes`, `depth` or that of the field.
    ///
    /// ```
    /// use ceyx_contracts::document::{Identifier, LimitName};
    ///
    /// assert_eq!(LimitName::DocumentBytes.as_str(), "document_bytes");
    /// assert_eq!(LimitName::Depth.as_str(), "depth");
    /// let field = LimitName::Field(Identifier::parse("title_length").unwrap());
    /// assert_eq!(field.as_str(), "title_length");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::DocumentBytes => "document_bytes",
            Self::Depth => "depth",
            Self::Field(identifier) => identifier.as_str(),
        }
    }
}

/// The limit a document is over: its name and its value (CON-1.13).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LimitBreach {
    /// The limit.
    name: LimitName,
    /// The value of the limit.
    value: u64,
}

impl LimitBreach {
    /// The breach of the limit `name`, whose value is `value`.
    ///
    /// ```
    /// use ceyx_contracts::document::{LimitBreach, LimitName};
    ///
    /// let breach = LimitBreach::new(LimitName::Depth, 8);
    /// assert_eq!(breach.name(), &LimitName::Depth);
    /// assert_eq!(breach.value(), 8);
    /// ```
    #[must_use]
    pub const fn new(name: LimitName, value: u64) -> Self {
        Self { name, value }
    }

    /// The limit.
    ///
    /// ```
    /// use ceyx_contracts::document::{LimitBreach, LimitName};
    ///
    /// assert_eq!(LimitBreach::new(LimitName::DocumentBytes, 1_024).name(), &LimitName::DocumentBytes);
    /// ```
    #[must_use]
    pub const fn name(&self) -> &LimitName {
        &self.name
    }

    /// The value of the limit.
    ///
    /// ```
    /// use ceyx_contracts::document::{LimitBreach, LimitName};
    ///
    /// assert_eq!(LimitBreach::new(LimitName::DocumentBytes, 1_024).value(), 1_024);
    /// ```
    #[must_use]
    pub const fn value(&self) -> u64 {
        self.value
    }
}

/// Where a place is in document order (CON-1.19). Opaque; only its order means something.
///
/// A value of the document has its rank in document order (the root is 0). A place that is
/// not in the document comes just after the last value inside its nearest ancestor that is,
/// and before any value that follows that ancestor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentPosition {
    /// The rank of the value, or of the last value inside the nearest ancestor.
    rank: u64,
    /// Whether the place is absent, and so just after `rank`.
    after: bool,
}

impl DocumentPosition {
    /// The start of the document: that of a finding that is the only one of its document.
    pub const START: Self = Self::at(0);

    /// The position of the value of rank `rank`.
    pub(super) const fn at(rank: u64) -> Self {
        Self { rank, after: false }
    }

    /// The position just after the value of rank `rank`.
    pub(super) const fn after(rank: u64) -> Self {
        Self { rank, after: true }
    }
}

/// One finding: a code of the registry, its place and position, the accepted values and,
/// for a limit of the document, the limit (CON-1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The code of the registry.
    code: ErrorCode,
    /// The place, as a JSON Pointer.
    place: JsonPointer,
    /// The position of the place in the document.
    position: DocumentPosition,
    /// The values that would have been accepted; empty when none are known.
    accepted: Vec<AcceptedValue>,
    /// The limit the document is over, for `CYX_CON_LIMIT` only.
    limit: Option<LimitBreach>,
}

impl Finding {
    /// The finding of `code` at `place`, with the values that would have been accepted.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    ///     MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// assert_eq!(finding.code(), ErrorCode::CON_ID_INVALID);
    /// assert_eq!(finding.place(), &place);
    /// assert_eq!(finding.limit(), None);
    /// ```
    #[must_use]
    pub const fn new(
        code: ErrorCode,
        place: JsonPointer,
        position: DocumentPosition,
        accepted: Vec<AcceptedValue>,
    ) -> Self {
        Self {
            code,
            place,
            position,
            accepted,
            limit: None,
        }
    }

    /// The finding `CYX_CON_LIMIT` at `place` for `breach`; the accepted value is the value of
    /// the limit, when it fits in an integer.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, LimitBreach,
    ///     LimitName, MaxDepth, MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// let breach = LimitBreach::new(LimitName::Depth, 8);
    /// let over = Finding::over_limit(place.clone(), document.position_of(&place), breach.clone());
    /// assert_eq!(over.code(), ErrorCode::CON_LIMIT);
    /// assert_eq!(over.limit(), Some(&breach));
    /// assert_eq!(over.accepted(), [AcceptedValue::Integer(8)]);
    /// assert_ne!(over, finding);
    /// ```
    #[must_use]
    pub fn over_limit(place: JsonPointer, position: DocumentPosition, breach: LimitBreach) -> Self {
        let accepted = i64::try_from(breach.value())
            .map(AcceptedValue::Integer)
            .into_iter()
            .collect();
        Self {
            code: ErrorCode::CON_LIMIT,
            place,
            position,
            accepted,
            limit: Some(breach),
        }
    }

    /// The same finding with the code `code`: a contract whose limits have codes of their own, as a
    /// view state (CON-8.18).
    ///
    /// ```
    /// use ceyx_contracts::document::{DocumentPosition, Finding, JsonPointer, LimitBreach, LimitName};
    /// use ceyx_contracts::error::ErrorCode;
    ///
    /// let breach = LimitBreach::new(LimitName::Depth, 8);
    /// let finding = Finding::over_limit(JsonPointer::root(), DocumentPosition::START, breach)
    ///     .with_code(ErrorCode::VIEW_TOO_LARGE);
    /// assert_eq!(finding.code(), ErrorCode::VIEW_TOO_LARGE);
    /// assert!(finding.limit().is_some());
    /// ```
    #[must_use]
    pub fn with_code(self, code: ErrorCode) -> Self {
        Self { code, ..self }
    }

    /// The code of the registry.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    ///     MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// assert_eq!(finding.code(), ErrorCode::CON_ID_INVALID);
    /// ```
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }

    /// The place, as a JSON Pointer.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    ///     MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// assert_eq!(finding.place().as_str(), "/kind");
    /// ```
    #[must_use]
    pub const fn place(&self) -> &JsonPointer {
        &self.place
    }

    /// The position of the place in the document.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    ///     MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// assert_eq!(finding.position(), document.position_of(&place));
    /// ```
    #[must_use]
    pub const fn position(&self) -> DocumentPosition {
        self.position
    }

    /// The values that would have been accepted; empty when none are known.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    ///     MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// assert_eq!(finding.accepted(), [AcceptedValue::Text("folder".to_owned())]);
    /// ```
    #[must_use]
    pub fn accepted(&self) -> &[AcceptedValue] {
        &self.accepted
    }

    /// The limit the document is over, for `CYX_CON_LIMIT` only.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    ///     MaxDocumentBytes, read_document,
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
    /// let place = JsonPointer::root().property("kind");
    /// let accepted = vec![AcceptedValue::Text("folder".to_owned())];
    /// let finding = Finding::new(ErrorCode::CON_ID_INVALID, place.clone(), document.position_of(&place), accepted);
    /// assert_eq!(finding.limit(), None);
    /// ```
    #[must_use]
    pub const fn limit(&self) -> Option<&LimitBreach> {
        self.limit.as_ref()
    }
}
