//! The contract documents and their strict reading and canonical writing (CON-1).
//!
//! This module does the part of strict reading that does not depend on any one contract's
//! schema: the size and depth of a document (CON-1.13), JSON itself and repeated property names
//! (CON-1.2, CON-1.12), `null` (CON-1.12), numbers (CON-1.9), NFC (CON-1.12), the envelope
//! `contract` and `contract_version` (CON-1.2, CON-1.21), identifiers (CON-1.6) and findings
//! with their place and order (CON-1.19). It also writes the canonical form (RFC 8785, CON-1.5)
//! and the identity of a document.
//!
//! At the places a schema marks with `x-ceyx-values`, the values of Accipiter (CON-1.27), it
//! accepts `null` and every number, keeps each value with its form ([`AccipiterValue`]) and
//! writes its numbers in the form of RFC 8785.
//!
//! It also reads a JSON object that is not a contract, [`read_json_object`], for a caller that
//! picks its members by name (technology 9.2), and [`read_open_json_object`], which also
//! accepts `null` and every number, for JSON whose unread members may hold any value
//! (SGN-3.6).
//!
//! The schema part of strict reading (CON-1.2: an unknown field, a missing field, a value of
//! the wrong type or outside a closed list; the references of CON-1.14; the limits of each
//! field) is done by the readers generated from the schemas, which build on [`ReadDocument`],
//! [`ReadDocument::position_of`], [`Findings`], [`check_identifiers`] and the functions of
//! [`patterns`].
//!
//! Two checks come from the caller (8.7), because their modules are above Contracts: whether
//! a text is in NFC (Text, module 5) and SHA-256 (Crypto, module 7). The composition root
//! passes them; this crate holds no NFC table and no hash.

mod accepted;
mod accipiter_value;
mod canonical;
mod contract_name;
mod finding;
mod findings;
mod identifier;
mod json_object;
mod limits;
mod open_json_object;
mod parse;
pub mod patterns;
mod pointer;
mod read;
mod read_tree;
mod shape;
mod tree;

pub use accepted::ReadDocument;
pub(crate) use accipiter_value::MarkedPlaces;
pub use accipiter_value::{AccipiterNumber, AccipiterValue};
pub use canonical::{DocumentIdentity, canonical_bytes};
pub use contract_name::{ContractName, ContractVersion};
pub use finding::{AcceptedValue, DocumentPosition, Finding, LimitBreach, LimitName};
pub use findings::{Findings, Rejection};
pub use identifier::{Identifier, check_identifiers};
pub use json_object::read_json_object;
pub use limits::{DocumentLimits, MaxDepth, MaxDocumentBytes};
pub use open_json_object::read_open_json_object;
pub use pointer::JsonPointer;
pub use read::read_document;
pub use read_tree::read_document_tree;
pub use tree::{Node, SafeInteger};

/// The rejection of `first` and `more`, sorted and capped (CON-1.19): how the readers generated
/// from the schemas answer their findings.
pub(crate) fn rejection_of(first: Finding, more: Vec<Finding>) -> Rejection {
    Rejection::of(first, more)
}

#[cfg(test)]
mod tests;
