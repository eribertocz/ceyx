//! The answer of an ask that travels as a stream: what is said before its rows and after them
//! (CON-10.16, CON-10.17). Its fields have the forms of `ceyx.panel_result` (CON-10.15), and are
//! written by its generated writer.

use std::fmt;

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

/// The most receipts, and the most failed queries, of an answer (CON-10.15).
const MOST_QUERIES: usize = 11;

/// The parts that may travel as a stream: every one but the members of a filter (CON-10.16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamPart {
    /// `values`.
    Values,
    /// `totals`.
    Totals,
    /// `headers`.
    Headers,
    /// `block`.
    Block,
    /// `level`.
    Level,
    /// `count`.
    Count,
    /// `detail_window`.
    DetailWindow,
}

impl From<StreamPart> for PanelResultPart {
    fn from(part: StreamPart) -> Self {
        match part {
            StreamPart::Values => Self::Values,
            StreamPart::Totals => Self::Totals,
            StreamPart::Headers => Self::Headers,
            StreamPart::Block => Self::Block,
            StreamPart::Level => Self::Level,
            StreamPart::Count => Self::Count,
            StreamPart::DetailWindow => Self::DetailWindow,
        }
    }
}

/// The states of an answer whose stream was verified (CON-10.17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamState {
    /// `ready`: every query answered.
    Ready,
    /// `no_results`: the queries found nothing.
    NoResults,
    /// `partial`: these queries failed or are missing, from 1 to 11.
    Partial(Vec<PanelResultFailedQuery>),
}

/// What is known of an answer before its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultHead {
    /// The `ask` of the request.
    pub ask: String,
    /// The panel.
    pub panel: Identifier,
    /// The part asked.
    pub part: StreamPart,
    /// The `sequence` of the request (CON-9.4).
    pub sequence: SafeInteger,
    /// The columns of the rows.
    pub columns: Vec<PanelResultColumn>,
}

/// What is known of an answer once its receipts were verified. Its `Debug` shows no value
/// (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct VerifiedTail {
    /// The state.
    pub state: StreamState,
    /// The receipts, from 1 to 11.
    pub receipts: Vec<PanelResultReceipt>,
    /// The oldest moment of the data; `None` when a receipt has none.
    pub data_as_of: Option<Instant>,
    /// The weakest confidence.
    pub confidence: PanelResultConfidence,
    /// The notices of every receipt.
    pub notices: Vec<PanelResultNoticesItem>,
    /// What Ceyx calculated.
    pub calculated: Option<Vec<PanelResultCalculatedColumn>>,
    /// The other form the panel must be shown in, if any.
    pub fallback: Option<PanelResultFallback>,
    /// Whether more remain.
    pub more: Option<PanelResultMore>,
    /// "What changed".
    pub then: Option<PanelResultThen>,
    /// The times.
    pub timing: PanelResultTiming,
}

impl fmt::Debug for VerifiedTail {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VerifiedTail")
            .field("state", &self.state)
            .field("receipts", &self.receipts.len())
            .finish_non_exhaustive()
    }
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

/// Whether `tail` has as many receipts and failed queries as an answer has.
pub(super) fn is_answer(tail: &ResultTail) -> bool {
    let fits = |count: usize| (1..=MOST_QUERIES).contains(&count);
    match tail {
        ResultTail::Verified(verified) => {
            let failed = match &verified.state {
                StreamState::Partial(failed) => fits(failed.len()),
                StreamState::Ready | StreamState::NoResults => true,
            };
            failed && fits(verified.receipts.len())
        }
        ResultTail::Failed { .. } => true,
    }
}

/// Whether every row of `document` has one cell for each of its columns, those of its parts and of
/// `then` included, and every calculated column one value for each row (CON-10.15, CON-10.19).
pub(super) fn has_whole_rows(document: &PanelResultDocument) -> bool {
    let columns = document.columns.as_ref().map_or(0, Vec::len);
    let of_then = document.then.as_ref().and_then(|then| then.rows.as_ref());
    let parts = document.parts.iter().flatten();
    let calculated = document.calculated.iter().flatten();
    [document.rows.as_ref(), of_then]
        .into_iter()
        .flatten()
        .map(|rows| (rows, columns))
        .chain(parts.map(|part| (&part.rows, part.columns.len())))
        .all(|(rows, columns)| rows.iter().all(|row| row.len() == columns))
        && document.rows.as_ref().is_none_or(|rows| {
            calculated
                .into_iter()
                .all(|column| column.values.len() == rows.len())
        })
}

/// The payload of `head`.
pub(super) fn head_payload(head: &ResultHead) -> Vec<u8> {
    let document = PanelResultDocument {
        ask: head.ask.clone(),
        panel: Some(head.panel.clone()),
        part: head.part.into(),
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
pub(super) fn end_payload(answered: usize) -> Vec<u8> {
    format!("{{\"answered\":{answered}}}").into_bytes()
}

/// A `tail` that says `verified`.
fn verified_node(tail: &VerifiedTail) -> Node {
    let (state, partial) = match &tail.state {
        StreamState::Ready => (PanelResultState::Ready, None),
        StreamState::NoResults => (PanelResultState::NoResults, None),
        StreamState::Partial(failed) => (PanelResultState::Partial, Some(failed.clone())),
    };
    let document = PanelResultDocument {
        state,
        receipts: Some(tail.receipts.clone()),
        data_as_of: tail.data_as_of.clone(),
        confidence: Some(tail.confidence),
        notices: Some(tail.notices.clone()),
        calculated: tail.calculated.clone(),
        partial,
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
        parts: None,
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
