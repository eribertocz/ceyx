//! The parts of an answer once each of its queries ended (CON-10.7, CON-10.19).

use ceyx_context_calculations::HeldResult;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    PanelResultFailedQuery, PanelResultFailedQueryRole, PanelResultItem, PanelResultReceiptRole,
    Uuid,
};
use ceyx_planner::{AnswerPart, PartPosition, QueryPosition};
use ceyx_receipt_check::VerifiedReceipt;

use super::answer::Ends;
use super::asks::Answering;
use super::outcome::{Answered, AnsweredRows, QueryFailure};
use crate::failure::ViewingFailure;
use crate::opening::NotCurrent;

/// A part whose query answered, whole.
pub(super) struct FoundPart<'a> {
    /// Its place among the parts of the plan.
    pub(super) position: PartPosition,
    /// What the plan says of it.
    pub(super) planned: &'a AnswerPart,
    /// The answer.
    pub(super) answered: &'a Answered,
    /// The place of its receipt among those of the answer.
    pub(super) receipt: u32,
}

impl<'a> FoundPart<'a> {
    /// How many rows it has.
    pub(super) fn rows(&self) -> u64 {
        rows_of(self.answered)
    }

    /// Its result held whole, `None` when it is over the bound of PRF-3.4.
    pub(super) fn held(&self) -> Option<HeldResult<'a>> {
        match &self.answered.rows {
            AnsweredRows::Whole { result, .. } => HeldResult::new(&result.columns, &result.rows),
            AnsweredRows::Passed { kept, .. } => {
                let kept = kept.as_ref()?;
                HeldResult::new(&kept.columns, &kept.rows)
            }
        }
    }
}

/// How many rows `answered` has.
fn rows_of(answered: &Answered) -> u64 {
    match &answered.rows {
        AnsweredRows::Whole { result, .. } => u64::try_from(result.rows.len()).unwrap_or(u64::MAX),
        AnsweredRows::Passed { count, .. } => *count,
    }
}

/// The parts of an ask, once every one ended.
pub(super) struct Gathered<'a> {
    /// The part of the value, whose rows are those of the answer.
    pub(super) value: FoundPart<'a>,
    /// The others that answered, in the order of the plan.
    pub(super) beside: Vec<FoundPart<'a>>,
    /// The verified receipt of each query that answered, with the role of the first of its parts.
    pub(super) receipts: Vec<(PanelResultReceiptRole, &'a VerifiedReceipt)>,
    /// The parts that failed, and those that could not be asked.
    pub(super) failed: Vec<PanelResultFailedQuery>,
}

/// Why an ask has no answer: what the whole answer says then.
pub(super) enum NoAnswer {
    /// The failure of the query of its rows.
    Failed(ViewingFailure),
    /// The opening is no longer current.
    NotCurrent(NotCurrent),
}

impl From<&QueryFailure> for NoAnswer {
    fn from(failure: &QueryFailure) -> Self {
        match failure {
            QueryFailure::Failed(failure) => Self::Failed(failure.clone()),
            QueryFailure::NotCurrent(not_current) => Self::NotCurrent(not_current.clone()),
        }
    }
}

/// The failure of a defect of Ceyx.
fn internal() -> NoAnswer {
    NoAnswer::Failed(Failure::internal().into())
}

/// The answer of `part`, unless its query failed or was cut by its limit: a result with a row more
/// than the part may have is not whole, and is never shown as if it were (PRI-1).
fn answer_of<'a>(part: &AnswerPart, ends: &'a Ends) -> Result<&'a Answered, NoAnswer> {
    let end = ends.get(&part.query).ok_or_else(internal)?;
    let answered = end.outcome.as_ref().map_err(NoAnswer::from)?;
    let most = part.most_rows.and_then(|most| u64::try_from(most).ok());
    if most.is_some_and(|most| rows_of(answered) > most) {
        let cut = Failure::new(ErrorCode::ADM_CALL_TOO_LARGE);
        return Err(NoAnswer::Failed(cut.into()));
    }
    Ok(answered)
}

/// The query of the role `role` that failed with `failure`, which would have answered `item`.
fn failed_query(
    role: PanelResultReceiptRole,
    item: Option<PanelResultItem>,
    failure: &ViewingFailure,
    request_id: &Uuid,
) -> Result<PanelResultFailedQuery, NoAnswer> {
    Ok(PanelResultFailedQuery {
        error: Box::new(failure.document(request_id)),
        item,
        role: PanelResultFailedQueryRole::from_text(role.as_str()).ok_or_else(internal)?,
    })
}

/// Gathers what `ends` say of the parts of `answering`, in the request `request_id`.
///
/// # Errors
///
/// Why the ask has no answer: the part of the value failed, or the opening is no longer current.
pub(super) fn gathered<'a>(
    answering: &'a Answering,
    ends: &'a Ends,
    request_id: &Uuid,
) -> Result<Gathered<'a>, NoAnswer> {
    let mut value = None;
    let (mut beside, mut receipts, mut failed) = (Vec::new(), Vec::new(), Vec::new());
    let mut queries: Vec<QueryPosition> = Vec::new();
    for (index, planned) in answering.parts.iter().enumerate() {
        let answered = match answer_of(planned, ends) {
            Ok(answered) => answered,
            Err(NoAnswer::Failed(failure)) if index > 0 => {
                // The fields of a part come before the metric that says which one it is.
                let item = planned.columns.last().map(|column| column.item.clone());
                failed.push(failed_query(planned.role, item, &failure, request_id)?);
                continue;
            }
            Err(no_answer) => return Err(no_answer),
        };
        let known = queries.iter().position(|query| *query == planned.query);
        let receipt = known.unwrap_or_else(|| {
            queries.push(planned.query);
            receipts.push((planned.role, &answered.receipt));
            queries.len() - 1
        });
        let found = FoundPart {
            position: PartPosition(index),
            planned,
            answered,
            receipt: u32::try_from(receipt).map_err(|_| internal())?,
        };
        if index == 0 {
            value = Some(found);
        } else {
            beside.push(found);
        }
    }
    for part in &answering.not_asked {
        let failure = part.failure.into();
        let item = Some(part.item.clone());
        failed.push(failed_query(part.role, item, &failure, request_id)?);
    }
    Ok(Gathered {
        value: value.ok_or_else(internal)?,
        beside,
        receipts,
        failed,
    })
}
