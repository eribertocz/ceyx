//! The findings of one document, sorted, without repeats and capped (CON-1.19).

use std::collections::BTreeSet;

use super::finding::Finding;

/// The most findings one answer carries (CON-1.19).
const MAXIMUM_FINDINGS: usize = 100;

/// The findings of one document: sorted by position, then by the text of the code, then by
/// the text of the place; a finding equal in code and place to one before it is dropped; at
/// most 100 are kept and the rest counted (CON-1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Findings {
    /// The findings kept, in order.
    kept: Vec<Finding>,
    /// How many were left out after dropping repeats.
    omitted: usize,
}

impl Findings {
    /// The findings of `findings`, sorted, without repeats and capped.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    ///     MaxDepth, MaxDocumentBytes, Rejection, read_document,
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
    /// let findings = Findings::new([finding.clone(), finding.clone()]);
    /// assert_eq!(findings.as_slice(), [finding]);
    /// assert_eq!(findings.omitted(), 0);
    /// ```
    #[must_use]
    pub fn new(findings: impl IntoIterator<Item = Finding>) -> Self {
        let mut sorted: Vec<Finding> = findings.into_iter().collect();
        sorted.sort_by(|left, right| {
            (left.position(), left.code().as_str(), left.place().as_str()).cmp(&(
                right.position(),
                right.code().as_str(),
                right.place().as_str(),
            ))
        });
        let mut seen = BTreeSet::new();
        sorted.retain(|finding| seen.insert((finding.code().as_str(), finding.place().clone())));
        let omitted = sorted.len().saturating_sub(MAXIMUM_FINDINGS);
        sorted.truncate(MAXIMUM_FINDINGS);
        Self {
            kept: sorted,
            omitted,
        }
    }

    /// The findings kept, in order: at most 100.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    ///     MaxDepth, MaxDocumentBytes, Rejection, read_document,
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
    /// assert_eq!(Findings::new([finding.clone()]).as_slice(), [finding]);
    /// ```
    #[must_use]
    pub fn as_slice(&self) -> &[Finding] {
        &self.kept
    }

    /// How many findings were left out after dropping repeats: 0 when 100 or fewer.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    ///     MaxDepth, MaxDocumentBytes, Rejection, read_document,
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
    /// assert_eq!(Findings::new([finding]).omitted(), 0);
    /// ```
    #[must_use]
    pub const fn omitted(&self) -> usize {
        self.omitted
    }

    /// Whether there is no finding.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    ///     MaxDepth, MaxDocumentBytes, Rejection, read_document,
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
    /// assert!(Findings::new([]).is_empty());
    /// assert!(!Findings::new([finding]).is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}

/// A document refused by strict reading, with at least one finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection(Findings);

impl Rejection {
    /// The rejection of `findings`, or `None` when there is none.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    ///     MaxDepth, MaxDocumentBytes, Rejection, read_document,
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
    /// assert!(Rejection::new(Findings::new([])).is_none());
    /// assert!(Rejection::new(Findings::new([finding])).is_some());
    /// ```
    #[must_use]
    pub fn new(findings: Findings) -> Option<Self> {
        (!findings.is_empty()).then_some(Self(findings))
    }

    /// The rejection of `first` and `more`, which holds at least `first`.
    pub(super) fn of(first: Finding, more: Vec<Finding>) -> Self {
        Self(Findings::new(std::iter::once(first).chain(more)))
    }

    /// The findings, never empty.
    ///
    /// ```
    /// use ceyx_contracts::document::{
    ///     AcceptedValue, ContractName, ContractVersion, DocumentLimits, Finding, Findings, JsonPointer,
    ///     MaxDepth, MaxDocumentBytes, Rejection, read_document,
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
    /// let rejection = Rejection::new(Findings::new([finding.clone()])).unwrap();
    /// assert_eq!(rejection.findings().as_slice(), [finding]);
    /// ```
    #[must_use]
    pub const fn findings(&self) -> &Findings {
        &self.0
    }
}
