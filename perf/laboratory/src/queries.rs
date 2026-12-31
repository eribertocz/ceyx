//! `POST /v1/query`, `/v1/requests/{id}` and `/v1/receipts/{id}` (Accipiter API-3, API-4,
//! API-6): the results built beforehand, each delivered with a receipt of its own.

use std::sync::Arc;

use hyper::body::Bytes;
use serde_json::{Map, Value, json};

use crate::answer::{Answer, Content};
use crate::case::Faults;
use crate::course::State;
use crate::door::Call;
use crate::instant;
use crate::laboratory::{Computed, Laboratory, Prepared, ResultBytes};
use crate::operation::Operation;
use crate::problem::Problem;
use crate::receipts::Delivery;
use crate::sessions::{Session, TIME_ZONE};

/// The body of a request that says no session, no instant and no time zone but that of the business:
/// what it asks depends on nothing else, in a session or without one, so that it is read once
/// (PRF-2.12).
#[derive(Clone)]
pub(crate) struct ReadBody {
    /// The result of its query.
    prepared: Arc<Prepared>,
    /// Whether it wants JSON.
    wants_json: bool,
    /// Its time zone.
    time_zone: String,
}

/// A query that was understood.
pub(crate) struct Asked {
    /// Its result.
    pub(crate) prepared: Arc<Prepared>,
    /// Whether it wants JSON.
    wants_json: bool,
    /// Its session.
    session: Option<Session>,
    /// Its "now".
    reference_time: String,
    /// Its time zone.
    time_zone: String,
}

/// The time zones a query without a session may ask, that of the business first: a few of the
/// IANA names, so that no list of them is needed. The rest are refused as unknown.
const TIME_ZONES: [&str; 5] = [
    TIME_ZONE,
    "America/New_York",
    "Asia/Tokyo",
    "Europe/Madrid",
    "UTC",
];

/// Reads the request of a query, in the order Accipiter checks it (Accipiter REC-2.3).
///
/// # Errors
///
/// The first error Accipiter would answer.
pub(crate) fn asked(laboratory: &Laboratory, call: &Call) -> Result<Asked, Problem> {
    if let Some(read) = laboratory.bodies.of(&call.body) {
        let session = call.session(laboratory, None)?;
        return Ok(read.asked(session, None));
    }
    let members: Map<String, Value> =
        serde_json::from_slice(&call.body).map_err(|_| Problem::malformed(""))?;
    check_members(&members)?;
    let reference_time = text(&members, "reference_time")?;
    let time_zone = text(&members, "time_zone")?;
    let session = call.session(laboratory, text(&members, "session")?)?;
    let conflicts = session.as_ref().is_some_and(|session| {
        reference_time.is_some_and(|text| text != session.reference_time)
            || time_zone.is_some_and(|text| text != TIME_ZONE)
    });
    if conflicts {
        return Err(Problem::of("ACC_REC_SESSION_CONFLICT"));
    }
    let time_zone = time_zone.unwrap_or(TIME_ZONE);
    if !TIME_ZONES.contains(&time_zone) {
        return Err(Problem::unknown_time_zone());
    }
    let query = members.get("query").ok_or_else(Problem::unknown_query)?;
    let key = ceyx_perf_fixtures::canonical(query);
    let prepared = laboratory.result(&key).ok_or_else(Problem::unknown_query)?;
    let wants_json = text(&members, "result_format")? == Some("json");
    if wants_json && prepared.bytes.json.is_none() {
        return Err(Problem::of("ACC_REC_RESULT_FORMAT_TOO_LARGE"));
    }
    let read = ReadBody {
        prepared,
        wants_json,
        time_zone: time_zone.to_owned(),
    };
    // In another time zone it conflicts with a session, whose ticket may come in the header.
    let says_the_same =
        !members.contains_key("session") && reference_time.is_none() && time_zone == TIME_ZONE;
    if says_the_same {
        laboratory.bodies.keep(&call.body, &read);
    }
    Ok(read.asked(session, reference_time))
}

impl ReadBody {
    /// The query in `session`, or at `reference_time`, or now.
    fn asked(self, session: Option<Session>, reference_time: Option<&str>) -> Asked {
        let pinned = session
            .as_ref()
            .map(|session| session.reference_time.clone());
        Asked {
            prepared: self.prepared,
            wants_json: self.wants_json,
            session,
            time_zone: self.time_zone,
            reference_time: pinned
                .or_else(|| reference_time.map(str::to_owned))
                .unwrap_or_else(|| instant::with_microseconds(instant::now())),
        }
    }
}

/// The member `name`, a text, of `members`.
fn text<'a>(members: &'a Map<String, Value>, name: &str) -> Result<Option<&'a str>, Problem> {
    match members.get(name) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(Problem::malformed(&format!("/{name}"))),
    }
}

/// Refuses a request in the order of Accipiter: its contract, a member that `accipiter.request`
/// does not have, one of another form, or not exactly one question.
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
    let is = |name: &str, accepts: fn(&Value) -> bool| {
        let is_right = members.get(name).is_none_or(accepts);
        is_right
            .then_some(())
            .ok_or_else(|| Problem::malformed(&format!("/{name}")))
    };
    for name in ["contract", "contract_version"] {
        if !members.contains_key(name) {
            return Err(Problem::malformed(&format!("/{name}")));
        }
    }
    is("contract", |value| value == "accipiter.request")?;
    is("contract_version", |value| value == "1.0.0")?;
    if let Some(name) = members.keys().find(|name| !KNOWN.contains(&name.as_str())) {
        return Err(Problem::malformed(&format!("/{name}")));
    }
    is("query", Value::is_object)?;
    is("sql", Value::is_string)?;
    is("time_zone", Value::is_string)?;
    is("reference_time", |value| {
        value.as_str().is_some_and(instant::is_instant)
    })?;
    is("session", Value::is_string)?;
    is("result_format", |value| value == "arrow" || value == "json")?;
    is("idempotency_key", Value::is_string)?;
    is("allow_background", Value::is_boolean)?;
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
    asked: &Asked,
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
    let current = laboratory.current();
    let session = asked.session.as_ref();
    let pinned = session.map_or(&current, |session| &session.pinned);
    let (computed_at, is_cached) = laboratory.computed(Computed {
        query: prepared.place,
        reference_time: asked.reference_time.clone(),
        time_zone: asked.time_zone.clone(),
        pinned: pinned.clone(),
    });
    let delivery = Delivery {
        call,
        session,
        pinned,
        time_zone: &asked.time_zone,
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
    let mut records = laboratory.records();
    // A query that was cancelled while its answer was made has none.
    let record = records
        .get_mut(&call.request_id)
        .filter(|record| record.state == State::Running)
        .ok_or_else(|| Problem::of("ACC_REC_CANCELLED"))?;
    record.rows = prepared.rows;
    record.bytes = bytes;
    record.receipt = Some(receipt);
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
    let receipt = records
        .get(call.identifier.as_deref().unwrap_or_default())
        .filter(|record| record.person == call.person && record.state == State::Succeeded)
        .and_then(|record| record.receipt.clone())
        .ok_or_else(|| Problem::of("ACC_RCP_NOT_FOUND"))?;
    Ok(Answer::of(200, Content::Signed(receipt)))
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
    let stops = is_cancelled && record.cancel();
    if stops {
        let since = laboratory.watch.times_forgotten();
        laboratory.watch.cancelled(Operation::Query, since);
    }
    let document = record.status(request_id);
    let status = if stops { 202 } else { 200 };
    Ok(Answer::of(status, Content::Document(document)))
}
