//! A query and its result (`accipiter.request`, `accipiter.result`, CON-1.22).

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::{AccipiterValue, Node};

use crate::failure::CallFailure;

/// The `Accipiter-Request-Id` of an answer: the identifier of its receipt (RCT-2.4).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestIdentifier(pub String);

/// A receipt exactly as Accipiter signed it: a compact JWS, not yet verified (RCT-1.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactReceipt(pub String);

/// The format a result is asked in (CON-10.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultFormat {
    /// `json`: a result the planner bounded.
    Json,
    /// `arrow`: a stream.
    Arrow,
}

/// A query of the planner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryRequest {
    /// The body of `accipiter.request`, as the planner wrote it.
    pub body: Node,
    /// The format of its result.
    pub format: ResultFormat,
}

/// The values a filter offers (CON-9.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValuesRequest {
    /// The body of Accipiter's "values of a field", as the planner wrote it.
    pub body: Node,
}

/// A whole result in `json`. Its `Debug` shows no value (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct JsonResult {
    /// The identifier of the answer that brought it.
    pub request_id: RequestIdentifier,
    /// Its receipt.
    pub receipt: CompactReceipt,
    /// Its columns.
    pub columns: Vec<ResultColumn>,
    /// Its rows, one value for each column.
    pub rows: Vec<Vec<AccipiterValue>>,
}

impl fmt::Debug for JsonResult {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("JsonResult")
            .field("request_id", &self.request_id)
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

/// The values a field has, as a filter offers them (CON-9.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferedValues {
    /// The values: one column.
    pub result: JsonResult,
    /// Whether the field may have more than those: Accipiter gives no cursor.
    pub may_have_more: bool,
}

/// The next bytes of a stream.
pub type ByteFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Option<Vec<u8>>, CallFailure>> + Send + 'a>>;

/// The bytes of a result in `arrow`, exactly as Accipiter sends them (CON-32.2). Dropping it
/// closes the answer, which cancels the query in Accipiter (CON-9.5).
pub trait ResultBytes: Send {
    /// The next bytes, `None` when the answer ended.
    ///
    /// # Errors
    ///
    /// The failure of the call: no byte for the time of PRF-4.5, or the connection cut.
    fn next(&mut self) -> ByteFuture<'_>;
}

/// A result in `arrow`, as it arrives. Its receipt is read by its identifier once the stream ended
/// (RCT-2.7).
pub struct ResultStream {
    /// The identifier of the answer that brings it.
    pub request_id: RequestIdentifier,
    /// Its bytes.
    pub bytes: Box<dyn ResultBytes>,
}

impl fmt::Debug for ResultStream {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResultStream")
            .field("request_id", &self.request_id)
            .finish_non_exhaustive()
    }
}

/// The answer of a query.
#[derive(Debug)]
pub enum QueryAnswer {
    /// The whole result.
    Json(JsonResult),
    /// The result as it arrives.
    Arrow(ResultStream),
}
