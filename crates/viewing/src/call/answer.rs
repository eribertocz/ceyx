//! The documents of the answers (CON-10.7, CON-10.8, CON-10.15, CON-10.17), each made only from
//! results whose receipts were verified.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ceyx_context_calculations::{Calculate, HeldResult};
use ceyx_contracts::document::{AccipiterValue, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::frames::{StreamState, VerifiedTail};
use ceyx_contracts::generated::{
    ErrorDocument, Instant, PanelResultCalculatedColumn, PanelResultConfidence,
    PanelResultContract, PanelResultDocument, PanelResultFailedQuery, PanelResultFailedQueryRole,
    PanelResultFallback, PanelResultFallbackReason, PanelResultFallbackType, PanelResultMember,
    PanelResultMore, PanelResultNotCurrent, PanelResultNoticesItem, PanelResultReceipt,
    PanelResultReceiptRole, PanelResultState, PanelResultTiming, Uuid,
};
use ceyx_planner::QueryPosition;
use ceyx_receipt_check::VerifiedReceipt;

use super::asks::{Answering, AskNames, Known};
use super::columns::columns_of;
use super::query::{Answered, AnsweredRows, QueryEnd, QueryFailure};
use crate::failure::ViewingFailure;
use crate::opening::NotCurrent;

/// The version of `ceyx.panel_result` written.
const RESULT_VERSION: &str = "1.0.0";

/// The most milliseconds of a time of an answer (CON-10.15).
const MOST_MILLISECONDS: u32 = 86_400_000;

/// What an answer is made with.
pub(super) struct Making<'a> {
    /// What the ask names.
    pub(super) names: &'a AskNames,
    /// The request.
    pub(super) request_id: &'a Uuid,
    /// The times of the answer.
    pub(super) timing: PanelResultTiming,
    /// The calculations of Ceyx.
    pub(super) calculations: &'a dyn Calculate,
    /// The type of the panel, when it can be shown as its own table (CON-10.7).
    pub(super) panel_type: Option<PanelResultFallbackType>,
}

/// How the queries of an ask ended, by their position.
pub(super) type Ends = BTreeMap<QueryPosition, Arc<QueryEnd>>;

/// The times of an answer that took `total` since the call was received, `waited` of it for Accipiter
/// (CON-10.7).
pub(super) fn timing_of(total: Duration, waited: Duration) -> PanelResultTiming {
    let waited = waited.min(total);
    PanelResultTiming {
        ceyx_ms: milliseconds(total - waited),
        waited_ms: milliseconds(waited),
    }
}

/// The whole milliseconds of `time`, at most those of a day, the most the contract holds.
fn milliseconds(time: Duration) -> SafeInteger {
    let whole = u32::try_from(time.as_millis()).unwrap_or(MOST_MILLISECONDS);
    SafeInteger::from(whole.min(MOST_MILLISECONDS))
}

/// What the receipts of an answer say together (CON-10.7).
struct Trust {
    /// Each receipt with its role.
    receipts: Vec<PanelResultReceipt>,
    /// The oldest moment of the data, none when one has none.
    data_as_of: Option<Instant>,
    /// The weakest confidence.
    confidence: PanelResultConfidence,
    /// Every notice, once.
    notices: Vec<PanelResultNoticesItem>,
}

/// An instant as the contracts write it, as something that is ordered: its seconds, then its
/// fraction.
fn ordered(instant: &Instant) -> (&str, &str) {
    let text = instant.as_str().trim_end_matches('Z');
    let (seconds, fraction) = text.split_once('.').unwrap_or((text, ""));
    (seconds, fraction.trim_end_matches('0'))
}

/// How weak `confidence` is.
const fn weakness(confidence: PanelResultConfidence) -> u8 {
    match confidence {
        PanelResultConfidence::Verifiable => 0,
        PanelResultConfidence::VerifiableWithWarnings => 1,
        PanelResultConfidence::NotReproducible => 2,
    }
}

impl Trust {
    /// What `receipts` say; `None` without one.
    fn of(receipts: &[(PanelResultReceiptRole, &VerifiedReceipt)]) -> Option<Self> {
        let verified = || receipts.iter().map(|(_, receipt)| *receipt);
        let moments: Option<Vec<&Instant>> = verified().map(VerifiedReceipt::data_as_of).collect();
        let oldest = moments.and_then(|moments| {
            let oldest = moments.into_iter().min_by_key(|instant| ordered(instant));
            oldest.cloned()
        });
        let weakest = verified()
            .map(VerifiedReceipt::confidence)
            .max_by_key(|confidence| weakness(*confidence))?;
        let is_said = |notice: &PanelResultNoticesItem| {
            verified().any(|receipt| receipt.notices().contains(notice))
        };
        Some(Self {
            receipts: receipts
                .iter()
                .map(|(role, receipt)| PanelResultReceipt {
                    from_cache: receipt.from_cache(),
                    id: receipt.request_id().0.clone(),
                    receipt: receipt.receipt().0.clone(),
                    role: *role,
                })
                .collect(),
            data_as_of: oldest,
            confidence: weakest,
            notices: PanelResultNoticesItem::ALL
                .into_iter()
                .filter(is_said)
                .collect(),
        })
    }
}

/// The queries of an ask, once every one ended.
struct Gathered<'a> {
    /// The answer whose rows are those of the ask.
    main: &'a Answered,
    /// The verified receipt of each query that answered.
    receipts: Vec<(PanelResultReceiptRole, &'a VerifiedReceipt)>,
    /// The answers beside the main one, with their role.
    beside: Vec<(PanelResultReceiptRole, &'a Answered)>,
    /// The queries that failed.
    failed: Vec<PanelResultFailedQuery>,
}

/// Why an ask has no answer: what the whole answer says then.
enum NoAnswer {
    /// The failure of the query of its rows.
    Failed(ViewingFailure),
    /// The opening is no longer current.
    NotCurrent(NotCurrent),
}

impl From<&QueryFailure> for NoAnswer {
    fn from(failure: &QueryFailure) -> Self {
        match failure {
            QueryFailure::Failed(failure) => Self::Failed(failure.clone()),
            QueryFailure::NotCurrent(not_current) => Self::NotCurrent(*not_current),
        }
    }
}

/// Gathers what `ends` say of the queries of `answering`.
fn gathered<'a>(
    answering: &Answering,
    ends: &'a Ends,
    request_id: &Uuid,
) -> Result<Gathered<'a>, NoAnswer> {
    let internal = || NoAnswer::Failed(Failure::internal().into());
    let mut main = None;
    let (mut receipts, mut beside, mut failed) = (Vec::new(), Vec::new(), Vec::new());
    for (index, role) in answering.queries.iter().enumerate() {
        let end = ends.get(&role.query).ok_or_else(internal)?;
        match &end.outcome {
            Ok(answered) => {
                receipts.push((role.role, &answered.receipt));
                if index == 0 {
                    main = Some(answered);
                } else {
                    beside.push((role.role, answered));
                }
            }
            Err(failure) => match NoAnswer::from(failure) {
                NoAnswer::Failed(failure) if index > 0 => failed.push(PanelResultFailedQuery {
                    error: Box::new(failure.document(request_id)),
                    role: PanelResultFailedQueryRole::from_text(role.role.as_str())
                        .ok_or_else(internal)?,
                }),
                no_answer => return Err(no_answer),
            },
        }
    }
    Ok(Gathered {
        main: main.ok_or_else(internal)?,
        receipts,
        beside,
        failed,
    })
}

impl Making<'_> {
    /// A document with what every answer has, in `state`.
    fn document(&self, state: PanelResultState) -> PanelResultDocument {
        PanelResultDocument {
            ask: self.names.ask.clone(),
            calculated: None,
            columns: None,
            confidence: None,
            contract: PanelResultContract::CeyxPanelResult,
            contract_version: RESULT_VERSION.to_owned(),
            data_as_of: None,
            error: None,
            fallback: None,
            filter: self.names.filter.clone(),
            members: None,
            more: None,
            not_current: None,
            notices: None,
            panel: self.names.panel.clone(),
            part: self.names.result_part(),
            partial: None,
            receipts: None,
            rows: None,
            sequence: self.names.sequence,
            state,
            then: None,
            timing: self.timing.clone(),
            waiting_for: None,
        }
    }

    /// The answer that says `failure`.
    pub(super) fn failed(&self, failure: &ViewingFailure) -> PanelResultDocument {
        PanelResultDocument {
            error: Some(Box::new(failure.document(self.request_id))),
            ..self.document(PanelResultState::Error)
        }
    }

    /// The answer `known` before any query.
    pub(super) fn known(&self, known: &Known) -> PanelResultDocument {
        match known {
            Known::Failed(failure) => self.failed(failure),
            Known::WaitingFor(filters) => PanelResultDocument {
                waiting_for: Some(filters.clone()),
                ..self.document(PanelResultState::WaitingForFilter)
            },
        }
    }

    /// The answer of an ask whose rows are here whole, once each of its queries ended.
    pub(super) fn whole(&self, answering: &Answering, ends: &Ends) -> PanelResultDocument {
        let found = gathered(answering, ends, self.request_id);
        let made = found.and_then(|gathered| {
            let made = self.ready(answering, gathered);
            made.map_err(|failure| NoAnswer::Failed(failure.into()))
        });
        match made {
            Ok(document) => document,
            Err(NoAnswer::Failed(failure)) => self.failed(&failure),
            Err(NoAnswer::NotCurrent(NotCurrent(reason))) => PanelResultDocument {
                not_current: Some(PanelResultNotCurrent { reason }),
                ..self.document(PanelResultState::NotCurrent)
            },
        }
    }

    /// The answer of verified results.
    fn ready(
        &self,
        answering: &Answering,
        gathered: Gathered<'_>,
    ) -> Result<PanelResultDocument, Failure> {
        let AnsweredRows::Whole {
            result,
            may_have_more,
        } = &gathered.main.rows
        else {
            return Err(Failure::internal());
        };
        let trust = Trust::of(&gathered.receipts).ok_or_else(Failure::internal)?;
        let columns = columns_of(&answering.columns, &result.columns);
        let held = HeldResult::new(&result.columns, &result.rows);
        let (calculated, fallback) = self.calculated(answering, held)?;
        let is_of_members = self.names.filter.is_some();
        let state = if !gathered.failed.is_empty() {
            PanelResultState::Partial
        } else if result.rows.is_empty() && !is_of_members {
            PanelResultState::NoResults
        } else {
            PanelResultState::Ready
        };
        let has_rows = state != PanelResultState::NoResults;
        let more = PanelResultMore {
            after: None,
            remain: *may_have_more,
            total: None,
        };
        let rows = if is_of_members {
            Vec::new()
        } else {
            result.rows.clone()
        };
        Ok(PanelResultDocument {
            calculated: calculated.filter(|_| has_rows),
            columns: match has_rows {
                true => Some(columns.ok_or_else(Failure::internal)?),
                false => None,
            },
            confidence: Some(trust.confidence),
            data_as_of: trust.data_as_of,
            fallback,
            members: is_of_members.then(|| members_of(&result.rows, &gathered.beside)),
            more: is_of_members.then_some(more),
            notices: Some(trust.notices),
            partial: (!gathered.failed.is_empty()).then_some(gathered.failed),
            receipts: Some(trust.receipts),
            rows: has_rows.then_some(rows),
            ..self.document(state)
        })
    }

    /// What Ceyx calculates from `held`, `None` when the result is over the bound of PRF-3.4: the
    /// values are then delivered without it, and `fallback` says so (CON-10.10).
    fn calculated(
        &self,
        answering: &Answering,
        held: Option<HeldResult<'_>>,
    ) -> Result<
        (
            Option<Vec<PanelResultCalculatedColumn>>,
            Option<PanelResultFallback>,
        ),
        Failure,
    > {
        if answering.calculations.is_empty() {
            return Ok((None, answering.fallback.clone()));
        }
        let Some(held) = held else {
            let too_many = self.panel_type.map(|r#type| PanelResultFallback {
                count: None,
                limit: None,
                reason: PanelResultFallbackReason::TooManyRowsToCalculate,
                r#type,
            });
            return Ok((None, answering.fallback.clone().or(too_many)));
        };
        let columns = answering.calculations.iter().map(|asked| {
            let column = self.calculations.column(asked, &held);
            column.map_err(|_| Failure::internal())
        });
        Ok((
            Some(columns.collect::<Result<_, _>>()?),
            answering.fallback.clone(),
        ))
    }

    /// The end of an answer whose rows passed as a stream, once each of its queries ended.
    ///
    /// # Errors
    ///
    /// Why it says `failed` (CON-10.17).
    pub(super) fn tail(
        &self,
        answering: &Answering,
        ends: &Ends,
    ) -> Result<VerifiedTail, Box<ErrorDocument>> {
        let failed = |failure: ViewingFailure| Box::new(failure.document(self.request_id));
        let internal = || failed(Failure::internal().into());
        let gathered =
            gathered(answering, ends, self.request_id).map_err(|no_answer| match no_answer {
                NoAnswer::Failed(failure) => failed(failure),
                NoAnswer::NotCurrent(_) => internal(),
            })?;
        let AnsweredRows::Passed { count, kept } = &gathered.main.rows else {
            return Err(internal());
        };
        let trust = Trust::of(&gathered.receipts).ok_or_else(internal)?;
        let held = kept.as_ref();
        let held = held.and_then(|kept| HeldResult::new(&kept.columns, &kept.rows));
        let calculated = self.calculated(answering, held);
        let (calculated, fallback) = calculated.map_err(|failure| failed(failure.into()))?;
        Ok(VerifiedTail {
            state: if !gathered.failed.is_empty() {
                StreamState::Partial(gathered.failed)
            } else if *count == 0 {
                StreamState::NoResults
            } else {
                StreamState::Ready
            },
            receipts: trust.receipts,
            data_as_of: trust.data_as_of,
            confidence: trust.confidence,
            notices: trust.notices,
            calculated,
            fallback,
            more: None,
            then: None,
            timing: self.timing.clone(),
        })
    }
}

/// The members a filter offers, those of `rows`, each with whether it has data under the other
/// filters when that was asked too (CON-9.14).
fn members_of(
    rows: &[Vec<AccipiterValue>],
    beside: &[(PanelResultReceiptRole, &Answered)],
) -> Vec<PanelResultMember> {
    let with_data = beside
        .iter()
        .find_map(|(role, answered)| match (role, &answered.rows) {
            (PanelResultReceiptRole::HasData, AnsweredRows::Whole { result, .. }) => Some(result),
            _ => None,
        });
    rows.iter()
        .filter_map(|row| row.first())
        .map(|value| PanelResultMember {
            has_data: with_data.map(|result| {
                let mut rows = result.rows.iter();
                rows.any(|row| row.first() == Some(value))
            }),
            label: label_of(value),
            value: value.clone(),
        })
        .collect()
}

/// The label of the member `value`: its own text, and none for a member without value, which the
/// interface names.
fn label_of(value: &AccipiterValue) -> String {
    match value {
        AccipiterValue::Text(text) => text.clone(),
        AccipiterValue::Boolean(value) => value.to_string(),
        AccipiterValue::Number(number) => number.get().to_string(),
        AccipiterValue::Null | AccipiterValue::List(_) | AccipiterValue::Object(_) => String::new(),
    }
}
