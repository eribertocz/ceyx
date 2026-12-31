//! The body of the routes of the library, `ceyx.library_request`, read strictly, and the fields
//! of its request (CON-62.1, CON-62.2, CON-62.6).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, Node,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Identity, LibraryRequestRequest, read_library_request};
use ceyx_http_server::{BodyLimit, InboundRequest, Reply};
use ceyx_text::normalization::is_nfc;

use super::refusal::body_invalid;

/// The most bytes of a `ceyx.library_request` (CON-62.6).
const REQUEST_BYTES: u64 = 65_536;

/// The greatest depth of a `ceyx.library_request`.
const REQUEST_DEPTH: u32 = 8;

/// A `ceyx.library_request` read: what it asks and its members.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LibraryRequest {
    /// What it asks.
    pub(super) request: LibraryRequestRequest,
    /// The document as read.
    pub(super) node: Node,
}

/// Reads the body of `request` as a `ceyx.library_request` whose `request` is one of
/// `accepted` (CON-62.1).
///
/// # Errors
///
/// The answer of a body that is not JSON (`CYX_HTTP_BODY_INVALID`), over its limit
/// (`CYX_HTTP_BODY_TOO_LARGE`), with the findings of its contract (CON-1.19), or of
/// another `request` (`CYX_HTTP_BODY_INVALID`).
pub(super) async fn read_request(
    request: InboundRequest,
    accepted: &[LibraryRequestRequest],
) -> Result<LibraryRequest, Reply> {
    let limit = BodyLimit::new(REQUEST_BYTES).ok_or_else(|| Reply::failure(Failure::internal()))?;
    let text = request
        .body
        .read_json(&request.head, limit)
        .await
        .map_err(Reply::failure)?;
    let internal = || Reply::failure(Failure::internal());
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(REQUEST_BYTES).ok_or_else(internal)?,
        depth: MaxDepth::new(REQUEST_DEPTH).ok_or_else(internal)?,
    };
    let read = read_document(
        text.as_bytes(),
        ContractName::LibraryRequest,
        &versions,
        limits,
        &is_nfc,
    )
    .map_err(Reply::rejection)?;
    let document = read_library_request(&read).map_err(Reply::rejection)?;
    if !accepted.contains(&document.request) {
        return Err(body_invalid());
    }
    Ok(LibraryRequest {
        request: document.request,
        node: document.as_read,
    })
}

/// The member `name` of the object `node`.
fn member<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

impl LibraryRequest {
    /// The text member `name`, which the schema checked.
    pub(super) fn text(&self, name: &str) -> Option<String> {
        match member(&self.node, name) {
            Some(Node::Text(text)) => Some(text.clone()),
            _ => None,
        }
    }

    /// The integer member `name`, which the schema checked.
    pub(super) fn integer(&self, name: &str) -> Option<usize> {
        match member(&self.node, name) {
            Some(Node::Integer(integer)) => usize::try_from(integer.get()).ok(),
            _ => None,
        }
    }

    /// The `id` member `name`.
    pub(super) fn id(&self, name: &str) -> Option<Identifier> {
        self.text(name).and_then(|text| Identifier::parse(&text))
    }

    /// The state `on` the act is made on (CON-16.9).
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when it is absent, which the schema excludes for every act that has it.
    pub(super) fn on(&self) -> Result<Identity, Failure> {
        self.identity("on")
    }

    /// The identity member `name`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when it is absent, which the schema excludes for every request that has it.
    pub(super) fn identity(&self, name: &str) -> Result<Identity, Failure> {
        self.text(name)
            .and_then(|text| Identity::parse(&text))
            .ok_or_else(Failure::internal)
    }

    /// Whether `try` is `true` (CON-62.3).
    pub(super) fn tried(&self) -> bool {
        matches!(member(&self.node, "try"), Some(Node::Boolean(true)))
    }

    /// The texts of the list member `name`, in their order; empty when absent.
    pub(super) fn texts(&self, name: &str) -> Vec<String> {
        match member(&self.node, name) {
            Some(Node::List(items)) => items
                .iter()
                .filter_map(|item| match item {
                    Node::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The objects of the list member `name`, in their order; empty when absent.
    pub(super) fn objects(&self, name: &str) -> Vec<(Option<String>, Option<String>, &Node)> {
        match member(&self.node, name) {
            Some(Node::List(items)) => items
                .iter()
                .map(|item| (text_of(item, "group"), text_of(item, "level"), item))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The object member `name`.
    pub(super) fn object(&self, name: &str) -> Option<&Node> {
        member(&self.node, name)
    }
}

/// The text member `name` of the object `node`.
pub(super) fn text_of(node: &Node, name: &str) -> Option<String> {
    match member(node, name) {
        Some(Node::Text(text)) => Some(text.clone()),
        _ => None,
    }
}
