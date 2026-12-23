//! `POST /admin/activity/verify` (`from`, `to`, as parameters; no body): the chains of the days
//! from `from` to `to`, at most 31,
//! checked as `ceyx activity verify` checks them, a day past `keep.activity` by its digest alone, on the server that answers, as
//! `ceyx.activity_verification` (CON-67.6, CON-15.12). It writes nothing and is not an act.

use ceyx_activity_log::verify::{Finding, FindingKind, RecordsKept, verify_days};
use ceyx_contracts::document::{SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityVerificationContract, ActivityVerificationDocument, ActivityVerificationFirstProblem,
    ActivityVerificationFirstProblemWhat, ActivityVerificationOutcome, Date,
    write_activity_verification,
};
use ceyx_http_server::{InboundRequest, Reply, ReplyBody, Status};

use super::days::DayRange;
use super::query::Query;
use super::routes::AdminRoutes;
use crate::activity::refusal::parameter_invalid;

/// The version of `ceyx.activity_verification` written (CON-67.6).
const VERIFICATION_VERSION: &str = "1.0.0";

/// The sequence of the digests of the days (STO-8.4), named by a day without its digest or a
/// digest whose signature fails.
const DIGESTS: &str = "activity/digests";

impl AdminRoutes<'_, '_> {
    /// The answer of `POST /admin/activity/verify` (`from`, `to`).
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
    pub(super) async fn verify(&self, request: InboundRequest) -> Result<Reply, Failure> {
        let query = match Query::read(&request.head.target, &["from", "to"]) {
            Ok(query) => query,
            Err(name) => return Ok(parameter_invalid(&name)),
        };
        let range = match DayRange::of(query.get("from"), query.get("to")) {
            Ok(range) => range,
            Err(invalid) => return Ok(parameter_invalid(invalid.name())),
        };
        let kept = RecordsKept {
            days: self.keep_activity_days,
            now: self.clock.wall_time(),
        };
        let (first, last) = (range.first(), range.last());
        let findings = verify_days(self.store, self.published_keys, first, last, kept).await?;
        let document = verification_document(range.days().len(), findings.first())?;
        let bytes = canonical_bytes(&write_activity_verification(&document));
        Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
    }
}

/// `ceyx.activity_verification` of `days` checked, whose first finding is `first`.
///
/// # Errors
///
/// [`Failure::internal`] for a finding whose day is not a date.
pub(super) fn verification_document(
    days: usize,
    first: Option<&Finding>,
) -> Result<ActivityVerificationDocument, Failure> {
    let days = i64::try_from(days)
        .ok()
        .and_then(SafeInteger::new)
        .ok_or_else(Failure::internal)?;
    let first_problem = first.map(problem_of).transpose()?;
    Ok(ActivityVerificationDocument {
        contract: ActivityVerificationContract::CeyxActivityVerification,
        contract_version: VERIFICATION_VERSION.to_owned(),
        days,
        outcome: if first_problem.is_some() {
            ActivityVerificationOutcome::Broken
        } else {
            ActivityVerificationOutcome::Whole
        },
        first_problem,
    })
}

/// The `first_problem` of `finding`: its day, the sequence it is about and what is wrong.
///
/// # Errors
///
/// [`Failure::internal`] for a day that is not a date.
fn problem_of(finding: &Finding) -> Result<ActivityVerificationFirstProblem, Failure> {
    let what = match finding.kind {
        FindingKind::MissingDay => ActivityVerificationFirstProblemWhat::MissingDay,
        FindingKind::MissingChain | FindingKind::ChainNotClosed | FindingKind::WrongCount => {
            ActivityVerificationFirstProblemWhat::MissingRecord
        }
        FindingKind::BrokenPrevious => ActivityVerificationFirstProblemWhat::AlteredRecord,
        FindingKind::SignatureInvalid => ActivityVerificationFirstProblemWhat::Signature,
    };
    let chain = match (&finding.server, finding.kind) {
        (
            Some(server),
            FindingKind::MissingChain
            | FindingKind::ChainNotClosed
            | FindingKind::WrongCount
            | FindingKind::BrokenPrevious,
        ) => {
            format!("activity/{}/{}", finding.day, server.as_str())
        }
        _ => DIGESTS.to_owned(),
    };
    Ok(ActivityVerificationFirstProblem {
        chain,
        day: Date::parse(&finding.day).ok_or_else(Failure::internal)?,
        record_id: finding.record_id.clone(),
        what,
    })
}
