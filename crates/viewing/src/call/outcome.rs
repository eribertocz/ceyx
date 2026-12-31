//! What a query tells its call, and how it ends.

use std::sync::Arc;
use std::time::Duration;

use ceyx_accipiter_client::JsonResult;
use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::error::Failure;
use ceyx_limits::WaitingQuery;
use ceyx_planner::QueryPosition;
use ceyx_receipt_check::VerifiedReceipt;
use tokio::sync::OwnedSemaphorePermit;

use super::keeping::KeptShare;
use crate::failure::ViewingFailure;
use crate::opening::NotCurrent;

/// What a query tells the call.
pub(crate) enum Step {
    /// The columns of a stream, before its first rows, with its places among the streams open at once,
    /// one for each ask that receives it.
    Columns(
        QueryPosition,
        Vec<ResultColumn>,
        Option<OwnedSemaphorePermit>,
    ),
    /// The next bytes of a stream.
    Rows(QueryPosition, Vec<u8>),
    /// It ended.
    Ended(QueryPosition, Box<QueryEnd>),
}

/// How a query ended.
pub(crate) struct QueryEnd {
    /// Its verified answer, or why there is none.
    pub(crate) outcome: Result<Answered, QueryFailure>,
    /// The time it waited for Accipiter, the queue included (CON-10.7).
    pub(crate) waited: Duration,
}

/// The verified answer of a query.
pub(crate) struct Answered {
    /// Its receipt.
    pub(crate) receipt: VerifiedReceipt,
    /// Its rows.
    pub(crate) rows: AnsweredRows,
}

/// Where the rows of an answer are.
pub(crate) enum AnsweredRows {
    /// Here, whole.
    Whole {
        /// The result.
        result: Arc<JsonResult>,
        /// Whether a field may have more values than these (CON-9.14).
        may_have_more: bool,
    },
    /// They passed.
    Passed {
        /// How many.
        count: u64,
        /// The rows kept to calculate from, `None` when they are not needed or are over the bound of
        /// PRF-3.4.
        kept: Option<KeptRows>,
    },
}

/// The rows of a stream kept whole, within the bound of PRF-3.4.
pub(crate) struct KeptRows {
    /// The columns.
    pub(crate) columns: Vec<ResultColumn>,
    /// The rows.
    pub(crate) rows: Vec<Vec<AccipiterValue>>,
    /// Their bytes among those of the call, given back with them.
    pub(crate) _share: KeptShare,
}

/// Why a query has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum QueryFailure {
    /// It failed.
    Failed(ViewingFailure),
    /// The opening can no longer be answered at its own moment (CON-9.15).
    NotCurrent(NotCurrent),
}

impl From<Failure> for QueryFailure {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure.into())
    }
}

/// What the call asks of a query besides its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct QueryUse {
    /// How many asks receive its rows as a stream.
    pub(crate) streams: u32,
    /// Whether its rows are kept to calculate from.
    pub(crate) keeps_rows: bool,
}

/// How a query enters its queue.
pub(crate) enum Entry {
    /// It joined already, in the order of the plan, or found the queue full.
    Joins(Result<WaitingQuery, Failure>, Option<OwnedSemaphorePermit>),
    /// It waits whole, outside the queue, for a place among the streams open at once (CON-32.3).
    AwaitsStream,
}
