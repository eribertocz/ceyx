//! A document that strict reading accepted (CON-1.2), and the positions of its places (CON-1.19).

use std::sync::OnceLock;

use super::contract_name::{ContractName, ContractVersion};
use super::finding::DocumentPosition;
use super::pointer::JsonPointer;
use super::shape::Shape;
use super::tree::Node;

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
    /// The positions of the values of the tree, found when a place is first asked for: only a
    /// document that is refused asks.
    shape: OnceLock<Shape>,
}

impl ReadDocument {
    /// The document of `contract` and `version` whose tree is `tree`, a [`Node::Object`] that
    /// strict reading accepted.
    pub(super) const fn new(contract: ContractName, version: ContractVersion, tree: Node) -> Self {
        Self {
            contract,
            version,
            tree,
            shape: OnceLock::new(),
        }
    }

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
        self.shape
            .get_or_init(|| Shape::of(&self.tree))
            .position_of(place)
    }
}
