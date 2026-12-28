//! `POST /v1/query`, `/v1/requests/{id}` and `/v1/receipts/{id}` (Accipiter API-3, API-4,
//! API-6): the results built beforehand, each delivered with a receipt of its own.

use std::sync::Arc;

use hyper::body::Bytes;
use serde_json::{Map, Value, json};

use crate::answer::{Answer, Content};
use crate::case::Faults;
use crate::door::Call;
use crate::instant;
use crate::laboratory::{Laboratory, Prepared, Record, ResultBytes, status_of};
use crate::problem::Problem;
use crate::receipts::Delivery;
use crate::sessions::{Session, TIME_ZONE};

/// A query that was understood.
pub(crate) struct Asked {
    /// Its canonical form.
    key: String,
    /// Its result.
    pub(crate) prepared: Arc<Prepared>,
    /// Whether it wants JSON.
    wants_json: bool,
    /// Its session.
    session: Option<Session>,
    /// Its "now".
    reference_time: String,
}

/// Reads the request of a query, in the order Accipiter checks it (Accipiter REC-2.3).
///
/// # Errors
///
/// The first error Accipiter would answer.
pub(crate) fn asked(laboratory: &Laboratory, call: &Call) -> Result<Asked, Problem> {
    let members: Map<String, Value> =
        serde_json::from_slice(&call.body).map_err(|_| Problem::malformed(""))?;
    check_members(&members)?;
    let session = call.session(laboratory, text(&members, "session")?)?;
    let reference_time = text(&members, "reference_time")?;
    let time_zone = text(&members, "time_zone")?;
    let conflicts = session.as_ref().is_some_and(|session| {
        reference_time.is_some_and(|text| text != session.reference_time)
            || time_zone.is_some_and(|text| text != TIME_ZONE)
    });
    if conflicts {
        return Err(Problem::of("ACC_REC_SESSION_CONFLICT"));
    }
    let query = members.get("query").ok_or_else(Problem::unknown_query)?;
    let key = ceyx_perf_fixtures::canonical(query);
    let prepared = laboratory.result(&key).ok_or_else(Problem::unknown_query)?;
    let wants_json = text(&members, "result_format")? == Some("json");
    if wants_json && prepared.bytes.json.is_none() {
        return Err(Problem::of("ACC_REC_RESULT_FORMAT_TOO_LARGE"));
    }
    let pinned = session
        .as_ref()
        .map(|session| session.reference_time.clone());
    Ok(Asked {
        key,
        prepared,
        wants_json,
        session,
        reference_time: pinned
            .or_else(|| reference_time.map(str::to_owned))
            .unwrap_or_else(|| instant::with_microseconds(instant::now())),
    })
}

/// The member `name`, a text, of `members`.
fn text<'a>(members: &'a Map<String, Value>, name: &str) -> Result<Option<&'a str>, Problem> {
    match members.get(name) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(Problem::malformed(&format!("/{name}"))),
    }
}

/// Refuses a request that has a member `accipiter.request` does not have, one of another form,
/// or not exactly one question.
fn check_members(members: &Map<String, Value>) -> Result<(), Problem> {
    const KNOWN: [&str; 10] = [
        "contract",
        "contract_version",
        "query",
        "sql",
        "time_zone",
        "reference_time",
        "session",
        "result_format",
        "idempotency_key",
        "allow_background",
    ];
    if let Some(name) = members.keys().find(|name| !KNOWN.contains(&name.as_str())) {
        return Err(Problem::malformed(&format!("/{name}")));
    }
    let is_of_version_1 = |text: &str| text.starts_with("1.");
    let is_format = |text: &str| matches!(text, "arrow" | "json");
    for (name, is_right) in [
        (
            "contract",
            text(members, "contract")? == Some("accipiter.request"),
        ),
        (
            "contract_version",
            text(members, "contract_version")?.is_some_and(is_of_version_1),
        ),
        (
            "result_format",
            text(members, "result_format")?.is_none_or(is_format),
        ),
    ] {
        if !is_right {
            return Err(Problem::malformed(&format!("/{name}")));
        }
    }
    if members.contains_key("query") == members.contains_key("sql") {
        return Err(Problem::of("ACC_REC_QUERY_OR_SQL").with("location", json!("")));
    }
    Ok(())
}

/// Answers the query `asked`, with the `faults` of its result.
///
/// # Errors
///
/// The error of a receipt that cannot be signed.
pub(crate) fn answer(
    laboratory: &Laboratory,
    call: &Call,
    asked: Asked,
    faults: &Faults,
) -> Result<Answer, Problem> {
    let prepared = &asked.prepared;
    let bytes = if faults.changed_value {
        let changed = prepared
            .question
            .built_with_a_changed_value(&prepared.fingerprint);
        ResultBytes::from(changed.map_err(|_| Problem::of("ACC_INTERNAL"))?)
    } else {
        prepared.bytes.clone()
    };
    let (computed_at, is_cached) = laboratory.computed(asked.key, asked.reference_time.clone());
    let delivery = Delivery {
        call,
        session: asked.session.as_ref(),
        computed_at,
        is_cached,
        reference_time: &asked.reference_time,
        columns: &prepared.meaning,
        rows: prepared.rows,
        fingerprint: &prepared.fingerprint,
    };
    let receipt = delivery.signed(laboratory, faults.wrong_signature)?;
    let (content, bytes) = match bytes.json.filter(|_| asked.wants_json) {
        Some(json) => {
            let parts = result_document(&call.request_id, json, &receipt);
            let bytes = parts.iter().map(Bytes::len).sum();
            (Content::Result(parts), bytes)
        }
        None => (Content::Stream(bytes.arrow.clone()), bytes.arrow.len()),
    };
    let record = Record {
        person: call.person.clone(),
        status: "running",
        rows: prepared.rows,
        bytes,
        receipt,
    };
    laboratory.records().insert(call.request_id.clone(), record);
    Ok(Answer::of(200, content))
}

/// The document `accipiter.result` of `result`, its columns and rows, with `receipt`.
fn result_document(request_id: &str, result: Bytes, receipt: &str) -> Vec<Bytes> {
    vec![
        format!(
            "{{\"contract\":\"accipiter.result\",\"contract_version\":\"1.1.0\",\
             \"request_id\":\"{request_id}\","
        )
        .into(),
        result,
        format!(",\"receipt\":\"{receipt}\"}}").into(),
    ]
}

/// The receipt of the request the call names, once its result was taken whole.
///
/// # Errors
///
/// `ACC_RCP_NOT_FOUND`, the same for one of another person and for one that does not exist.
pub(crate) fn receipt(laboratory: &Laboratory, call: &Call) -> Result<Answer, Problem> {
    let records = laboratory.records();
    let record = records
        .get(call.identifier.as_deref().unwrap_or_default())
        .filter(|record| record.person == call.person && record.status == "succeeded")
        .ok_or_else(|| Problem::of("ACC_RCP_NOT_FOUND"))?;
    Ok(Answer::of(200, Content::Signed(record.receipt.clone())))
}

/// The status of the request the call names; one in course is cancelled first when it
/// `is_cancelled`.
///
/// # Errors
///
/// `ACC_REC_REQUEST_NOT_FOUND`, the same for one of another person and for one that does not
/// exist.
pub(crate) fn status(
    laboratory: &Laboratory,
    call: &Call,
    is_cancelled: bool,
) -> Result<Answer, Problem> {
    let request_id = call.identifier.as_deref().unwrap_or_default();
    let mut records = laboratory.records();
    let record = records
        .get_mut(request_id)
        .filter(|record| record.person == call.person)
        .ok_or_else(|| Problem::of("ACC_REC_REQUEST_NOT_FOUND"))?;
    let stops = is_cancelled && record.status == "running";
    if stops {
        record.status = "cancelled";
        laboratory
            .watch
            .cancelled(crate::operation::Operation::Query);
    }
    let document = status_of(request_id, record);
    let status = if stops { 202 } else { 200 };
    Ok(Answer::of(status, Content::Document(document)))
}
