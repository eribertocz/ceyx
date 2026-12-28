//! The answer of an ask that travels as a stream: what is said before its rows and after them
//! (CON-10.16, CON-10.17). Its fields have the forms of `ceyx.panel_result` (CON-10.15), and are
//! written by its generated writer.

use crate::document::{Identifier, Node, SafeInteger, canonical_bytes};
use crate::generated::{
    ErrorDocument, Instant, PanelResultCalculatedColumn, PanelResultColumn, PanelResultConfidence,
    PanelResultContract, PanelResultDocument, PanelResultFailedQuery, PanelResultFallback,
    PanelResultMore, PanelResultNoticesItem, PanelResultPart, PanelResultReceipt, PanelResultState,
    PanelResultThen, PanelResultTiming, members, write_error, write_panel_result,
};

/// The version of `ceyx.panel_result` the frames are of.
const CONTRACT_VERSION: &str = "1.0.0";

/// The members of `ceyx.panel_result` that `head` holds (CON-10.16).
const HEAD_MEMBERS: [&str; 7] = [
    "ask",
    "columns",
    "contract",
    "contract_version",
    "panel",
    "part",
    "sequence",
];

/// The members of `ceyx.panel_result` that a `tail` that says `verified` holds, besides the verdict
/// (CON-10.17).
const TAIL_MEMBERS: [&str; 11] = [
    "calculated",
    "confidence",
    "data_as_of",
    "fallback",
    "more",
    "notices",
    "partial",
    "receipts",
    "state",
    "then",
    "timing",
];

/// What is known of an answer before its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultHead {
    /// The `ask` of the request.
    pub ask: String,
    /// The panel. The members of a filter never travel as a stream.
    pub panel: Identifier,
    /// The part asked.
    pub part: PanelResultPart,
    /// The `sequence` of the request (CON-9.4).
    pub sequence: SafeInteger,
    /// The columns of the rows.
    pub columns: Vec<PanelResultColumn>,
}

/// What is known of an answer once its receipts were verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedTail {
    /// `ready`, `no_results` or `partial`.
    pub state: PanelResultState,
    /// The receipts.
    pub receipts: Vec<PanelResultReceipt>,
    /// The oldest moment of the data; `None` when a receipt has none.
    pub data_as_of: Option<Instant>,
    /// The weakest confidence.
    pub confidence: PanelResultConfidence,
    /// The notices of every receipt.
    pub notices: Vec<PanelResultNoticesItem>,
    /// What Ceyx calculated.
    pub calculated: Option<Vec<PanelResultCalculatedColumn>>,
    /// The queries that failed, with the state `partial`.
    pub partial: Option<Vec<PanelResultFailedQuery>>,
    /// The other form the panel must be shown in, if any.
    pub fallback: Option<PanelResultFallback>,
    /// Whether more remain.
    pub more: Option<PanelResultMore>,
    /// "What changed".
    pub then: Option<PanelResultThen>,
    /// The times.
    pub timing: PanelResultTiming,
}

/// The end of an answer that travels as a stream, with its verdict (RCT-2.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultTail {
    /// `verified`: the rows are those the receipts sign.
    Verified(Box<VerifiedTail>),
    /// `failed`: a receipt that does not verify, or any failure after the `head`. The browser drops
    /// the rows.
    Failed {
        /// Why.
        error: Box<ErrorDocument>,
        /// The times.
        timing: PanelResultTiming,
    },
}

/// The payload of `head`.
pub(super) fn head_payload(head: &ResultHead) -> Vec<u8> {
    let document = PanelResultDocument {
        ask: head.ask.clone(),
        panel: Some(head.panel.clone()),
        part: head.part,
        columns: Some(head.columns.clone()),
        ..only_required(head.sequence)
    };
    canonical_bytes(&members_of(&document, &HEAD_MEMBERS, Vec::new()))
}

/// The payload of `tail`.
pub(super) fn tail_payload(tail: &ResultTail) -> Vec<u8> {
    canonical_bytes(&match tail {
        ResultTail::Verified(verified) => verified_node(verified),
        ResultTail::Failed { error, timing } => failed_node(error, timing),
    })
}

/// The payload of `end`, after `answered` answers.
pub(super) fn end_payload(answered: u32) -> Vec<u8> {
    format!("{{\"answered\":{answered}}}").into_bytes()
}

/// A `tail` that says `verified`.
fn verified_node(tail: &VerifiedTail) -> Node {
    let document = PanelResultDocument {
        state: tail.state,
        receipts: Some(tail.receipts.clone()),
        data_as_of: tail.data_as_of.clone(),
        confidence: Some(tail.confidence),
        notices: Some(tail.notices.clone()),
        calculated: tail.calculated.clone(),
        partial: tail.partial.clone(),
        fallback: tail.fallback.clone(),
        more: tail.more.clone(),
        then: tail.then.clone(),
        timing: tail.timing.clone(),
        ..only_required(tail.timing.ceyx_ms)
    };
    members_of(&document, &TAIL_MEMBERS, vec![verdict("verified")])
}

/// A `tail` that says `failed`.
fn failed_node(error: &ErrorDocument, timing: &PanelResultTiming) -> Node {
    let document = PanelResultDocument {
        timing: timing.clone(),
        ..only_required(timing.ceyx_ms)
    };
    let error = ("error".to_owned(), write_error(error));
    members_of(&document, &["timing"], vec![error, verdict("failed")])
}

/// The member `verdict` that says `word`.
fn verdict(word: &str) -> (String, Node) {
    ("verdict".to_owned(), Node::Text(word.to_owned()))
}

/// A document with only its required fields, each integer of them `integer`: what a frame does not
/// hold is never written from it.
fn only_required(integer: SafeInteger) -> PanelResultDocument {
    PanelResultDocument {
        ask: String::new(),
        calculated: None,
        columns: None,
        confidence: None,
        contract: PanelResultContract::CeyxPanelResult,
        contract_version: CONTRACT_VERSION.to_owned(),
        data_as_of: None,
        error: None,
        fallback: None,
        filter: None,
        members: None,
        more: None,
        not_current: None,
        notices: None,
        panel: None,
        part: PanelResultPart::Values,
        partial: None,
        receipts: None,
        rows: None,
        sequence: integer,
        state: PanelResultState::Ready,
        then: None,
        timing: PanelResultTiming {
            ceyx_ms: integer,
            waited_ms: integer,
        },
        waiting_for: None,
    }
}

/// An object of the members of `document` named in `names`, written as in a whole document, and
/// `more`.
fn members_of(document: &PanelResultDocument, names: &[&str], more: Vec<(String, Node)>) -> Node {
    let node = write_panel_result(document);
    let kept = members(&node)
        .into_iter()
        .flatten()
        .filter(|(name, _)| names.contains(&name.as_str()));
    Node::Object(kept.cloned().chain(more).collect())
}
