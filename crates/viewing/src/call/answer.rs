//! The documents of the answers (CON-10.7, CON-10.8, CON-10.15, CON-10.17), each made only from
//! results whose receipts were verified.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ceyx_context_calculations::Calculate;
use ceyx_contracts::document::{AccipiterValue, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::frames::{StreamState, VerifiedTail};
use ceyx_contracts::generated::{
    ErrorDocument, Instant, PanelRequestAskPart, PanelResultCalculatedColumn, PanelResultCardPart,
    PanelResultCardPartRole, PanelResultContract, PanelResultDocument, PanelResultFallback,
    PanelResultFallbackReason, PanelResultFallbackType, PanelResultMember, PanelResultMore,
    PanelResultNotCurrent, PanelResultReceiptRole, PanelResultState, PanelResultTiming, Uuid,
};
use ceyx_planner::QueryPosition;

use super::asks::{Answering, AskNames, Known};
use super::calculated::{Calculated, calculated};
use super::columns::columns_of;
use super::gathered::{FoundPart, Gathered, NoAnswer, gathered};
use super::outcome::{AnsweredRows, QueryEnd};
use super::trust::Trust;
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
    /// The "today" of the session of the opening (PRI-12).
    pub(super) today: &'a Instant,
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
        ceyx_ms: milliseconds(total.saturating_sub(waited)),
        waited_ms: milliseconds(waited),
    }
}

/// The whole milliseconds of `time`, at most those of a day, the most the contract holds.
fn milliseconds(time: Duration) -> SafeInteger {
    let whole = u32::try_from(time.as_millis()).unwrap_or(MOST_MILLISECONDS);
    SafeInteger::from(whole.min(MOST_MILLISECONDS))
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
            parts: None,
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
            Err(NoAnswer::NotCurrent(NotCurrent { reason, .. })) => PanelResultDocument {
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
        } = &gathered.value.answered.rows
        else {
            return Err(Failure::internal());
        };
        let trust = Trust::of(&gathered.receipts).ok_or_else(Failure::internal)?;
        let columns = columns_of(&gathered.value.planned.columns, &result.columns);
        let parts = self.parts(&gathered)?;
        let is_of_members = self.names.filter.is_some();
        let found_none = result.rows.is_empty() && parts.iter().all(|part| part.rows.is_empty());
        let state = if !gathered.failed.is_empty() {
            PanelResultState::Partial
        } else if found_none && !is_of_members {
            // Its receipts, and nothing else.
            return Ok(PanelResultDocument {
                confidence: Some(trust.confidence),
                data_as_of: trust.data_as_of,
                notices: Some(trust.notices),
                receipts: Some(trust.receipts),
                ..self.document(PanelResultState::NoResults)
            });
        } else {
            PanelResultState::Ready
        };
        let (calculated, fallback) = self.calculated(answering, &gathered)?;
        let more = PanelResultMore {
            after: None,
            remain: *may_have_more,
            total: None,
        };
        let members = is_of_members.then(|| members_of(&result.rows, &gathered.beside));
        let rows = members
            .as_ref()
            .map_or_else(|| result.rows.clone(), |_| Vec::new());
        Ok(PanelResultDocument {
            calculated,
            columns: Some(columns.ok_or_else(Failure::internal)?),
            confidence: Some(trust.confidence),
            data_as_of: trust.data_as_of,
            fallback,
            members,
            more: is_of_members.then_some(more),
            notices: Some(trust.notices),
            partial: (!gathered.failed.is_empty()).then_some(gathered.failed),
            parts: (!parts.is_empty()).then_some(parts),
            receipts: Some(trust.receipts),
            rows: Some(rows),
            ..self.document(state)
        })
    }

    /// The parts of a card beside its value, each as Accipiter gave it (CON-10.19); none for any other
    /// panel.
    fn parts(&self, gathered: &Gathered<'_>) -> Result<Vec<PanelResultCardPart>, Failure> {
        let is_card = self.panel_type == Some(PanelResultFallbackType::Kpi);
        if !is_card || self.names.part != PanelRequestAskPart::Values {
            return Ok(Vec::new());
        }
        let parts = gathered.beside.iter().filter_map(|found| {
            let role = PanelResultCardPartRole::from_text(found.planned.role.as_str())?;
            let AnsweredRows::Whole { result, .. } = &found.answered.rows else {
                return Some(Err(Failure::internal()));
            };
            let columns = columns_of(&found.planned.columns, &result.columns);
            let columns = columns.ok_or_else(Failure::internal);
            Some(columns.map(|columns| PanelResultCardPart {
                columns,
                receipt: found.receipt.into(),
                role,
                rows: result.rows.clone(),
            }))
        });
        parts.collect()
    }

    /// What Ceyx calculates beside the value, and the other form of the panel: when a result is over the
    /// bound of PRF-3.4 the values are delivered without any calculation, and it says so (CON-10.10).
    fn calculated(
        &self,
        answering: &Answering,
        gathered: &Gathered<'_>,
    ) -> Result<
        (
            Option<Vec<PanelResultCalculatedColumn>>,
            Option<PanelResultFallback>,
        ),
        Failure,
    > {
        let fallback = answering.fallback.clone();
        let asked = &answering.calculations;
        Ok(
            match calculated(self.calculations, asked, gathered, self.today)? {
                Calculated::Columns(columns) => {
                    ((!columns.is_empty()).then_some(columns), fallback)
                }
                Calculated::TooManyRows => {
                    let too_many = self.panel_type.map(|r#type| PanelResultFallback {
                        count: None,
                        limit: None,
                        reason: PanelResultFallbackReason::TooManyRowsToCalculate,
                        r#type,
                    });
                    (None, fallback.or(too_many))
                }
            },
        )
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
        let gathered = match gathered(answering, ends, self.request_id) {
            Ok(gathered) => gathered,
            Err(NoAnswer::Failed(failure)) => return Err(failed(failure)),
            Err(NoAnswer::NotCurrent(why)) => return Err(failed(why.failure())),
        };
        let trust = Trust::of(&gathered.receipts).ok_or_else(internal)?;
        let calculated = self.calculated(answering, &gathered);
        let (calculated, fallback) = calculated.map_err(|failure| failed(failure.into()))?;
        Ok(VerifiedTail {
            state: if !gathered.failed.is_empty() {
                StreamState::Partial(gathered.failed)
            } else if gathered.value.rows() == 0 {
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
fn members_of(rows: &[Vec<AccipiterValue>], beside: &[FoundPart<'_>]) -> Vec<PanelResultMember> {
    let with_data =
        beside
            .iter()
            .find_map(|found| match (found.planned.role, &found.answered.rows) {
                (PanelResultReceiptRole::HasData, AnsweredRows::Whole { result, .. }) => {
                    Some(result)
                }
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
