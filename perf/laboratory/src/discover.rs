//! The functions that say what there is: the capabilities, the catalog, the values of a field and
//! the freshness (Accipiter DIS-2, DIS-5, DIS-6, DIS-7).

use ceyx_perf_fixtures::{Built, Cell, Column, dates, model};
use serde_json::{Map, Value, json};

use crate::answer::{Answer, Content};
use crate::door::Call;
use crate::instant;
use crate::laboratory::Laboratory;
use crate::operation::Operation;
use crate::problem::Problem;
use crate::receipts::{DATA_AS_OF, Delivery, PUBLISHED_AT};
use crate::sessions::TIME_ZONE;
use crate::signing::{base64url, from_base64url};

/// The capabilities Accipiter publishes as the example of its contract, with the limits its
/// LIM-4.2 and LIM-4.3 have by default.
const CAPABILITIES: &str = include_str!("../accipiter/capabilities.json");

/// The elements of a page of the catalog when nobody says (Accipiter DIS-2.4a).
const PAGE: usize = 100;

/// The most elements of a page of the catalog.
const LARGEST_PAGE: usize = 500;

/// The most values of a field (Accipiter DIS-5.3).
const MOST_VALUES: usize = 1_000;

/// The capabilities of the person of `call`.
pub(crate) fn capabilities(laboratory: &Laboratory, call: &Call) -> Answer {
    let mut document: Value = serde_json::from_str(CAPABILITIES).unwrap_or_default();
    let mut functions: Vec<Value> = Operation::ALL
        .iter()
        .filter_map(|operation| serde_json::to_value(operation).ok())
        .collect();
    functions.sort_by_key(Value::to_string);
    document["functions"] = Value::Array(functions);
    let (last_minute, now) = laboratory.watch.usage(&call.person);
    let case = laboratory.case();
    if let Some(version) = &case.accipiter_version {
        document["accipiter_version"] = json!(version);
    }
    let limits = case.limits;
    for (name, value) in [
        ("timeout_seconds", limits.timeout_seconds),
        ("max_rows", limits.max_rows),
        ("max_result_bytes", limits.max_result_bytes),
        ("requests_per_minute", Some(limits.per_minute() as u64)),
        ("concurrent_requests", Some(limits.at_once() as u64)),
    ] {
        if let Some(value) = value {
            document["limits"][name] = json!(value);
        }
    }
    document["limits"]["daily_quota_seconds"] = Value::Null;
    document["usage"] = json!({
        "requests_last_minute": last_minute,
        "concurrent_requests": now,
        "quota_seconds_used": null,
    });
    Answer::document(document)
}

/// What a request for the catalog asks.
struct Page {
    /// Whether only the names are wanted.
    is_list: bool,
    /// The most elements.
    limit: usize,
    /// The cursor.
    cursor: Option<String>,
}

impl Page {
    /// Reads the parameters of `query`.
    fn read(query: &str) -> Result<Self, Problem> {
        let invalid = || Problem::of("ACC_DIS_REQUEST_INVALID");
        let mut page = Self {
            is_list: false,
            limit: PAGE,
            cursor: None,
        };
        for parameter in query.split('&').filter(|parameter| !parameter.is_empty()) {
            match parameter.split_once('=') {
                Some(("view", "full")) => page.is_list = false,
                Some(("view", "list")) => page.is_list = true,
                Some(("limit", text)) => {
                    let limit = text.parse().ok();
                    page.limit = limit
                        .filter(|limit| (1..=LARGEST_PAGE).contains(limit))
                        .ok_or_else(invalid)?;
                }
                Some(("cursor", text)) => page.cursor = Some(text.to_owned()),
                Some(("view", _)) => return Err(invalid()),
                _ => return Err(Problem::of("ACC_API_UNKNOWN_PARAMETER")),
            }
        }
        Ok(page)
    }

    /// The place its cursor names in the catalog `version`.
    fn first(&self, version: &str) -> Result<usize, Problem> {
        let Some(cursor) = &self.cursor else {
            return Ok(0);
        };
        from_base64url(cursor)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .and_then(|text| text.strip_prefix(&format!("{version} "))?.parse().ok())
            .ok_or_else(|| Problem::of("ACC_DIS_CURSOR_INVALID"))
    }
}

/// The catalog of the person of `call`, a page of it.
///
/// # Errors
///
/// The error of Accipiter for a wrong parameter, cursor or ticket.
pub(crate) fn catalog(laboratory: &Laboratory, call: &Call) -> Result<Answer, Problem> {
    let page = Page::read(&call.parameters)?;
    let session = call.session(laboratory, None)?;
    let current = laboratory.current();
    let pinned = session.as_ref().map_or(&current, |session| &session.pinned);
    let hidden = laboratory.case().hidden_from(&call.person);
    let mut document = model::catalog(&pinned.model, &hidden);
    let version = document["catalog_version"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let tag = format!("\"{version}\"");
    let headers = vec![
        ("etag", tag.clone()),
        ("vary", "Accept-Language".to_owned()),
        ("content-language", "und".to_owned()),
    ];
    if call.if_none_match.as_deref() == Some(tag.as_str()) {
        let mut answer = Answer::of(304, Content::Nothing);
        answer.headers = headers;
        return Ok(answer);
    }
    let first = page.first(&version)?;
    let elements: Vec<(&str, Value)> = ["datasets", "metrics"]
        .into_iter()
        .flat_map(|kind| match document[kind].take() {
            Value::Array(entries) => entries.into_iter().map(|entry| (kind, entry)).collect(),
            _ => Vec::new(),
        })
        .collect();
    document["datasets"] = json!([]);
    document["metrics"] = json!([]);
    let last = first.saturating_add(page.limit);
    if last < elements.len() {
        let cursor = base64url(format!("{version} {last}").as_bytes());
        document["next_cursor"] = json!(cursor);
    }
    for (kind, entry) in elements.into_iter().skip(first).take(page.limit) {
        let shown = if page.is_list { short(entry) } else { entry };
        if let Value::Array(entries) = &mut document[kind] {
            entries.push(shown);
        }
    }
    let mut answer = Answer::document(document);
    answer.headers = headers;
    Ok(answer)
}

/// The entry of the catalog with only its names.
fn short(entry: Value) -> Value {
    match entry {
        Value::Object(members) => {
            let kept = |name: &str| matches!(name, "reference" | "id" | "label" | "kind");
            Value::Object(members.into_iter().filter(|(name, _)| kept(name)).collect())
        }
        other => other,
    }
}

/// What a request for the values of a field asks.
struct Wanted {
    /// The field.
    field: String,
    /// The text a value holds, in lower case.
    contains: String,
    /// The most values.
    limit: usize,
    /// The ticket in the body.
    ticket: Option<String>,
}

impl Wanted {
    /// Reads `body`.
    fn read(body: &[u8]) -> Result<Self, Problem> {
        let members: Map<String, Value> =
            serde_json::from_slice(body).map_err(|_| Problem::malformed(""))?;
        let invalid = |name: &str| {
            Problem::of("ACC_DIS_REQUEST_INVALID").with("location", json!(format!("/{name}")))
        };
        let text = |name: &str| members.get(name).and_then(Value::as_str).map(str::to_owned);
        let known = ["field", "contains", "filter", "limit", "session"];
        if let Some(name) = members.keys().find(|name| !known.contains(&name.as_str())) {
            return Err(Problem::malformed(&format!("/{name}")));
        }
        if members.contains_key("filter") {
            return Err(Problem::unknown_query());
        }
        let limit = match members.get("limit") {
            None => MOST_VALUES,
            Some(value) => value
                .as_u64()
                .and_then(|limit| usize::try_from(limit).ok())
                .filter(|limit| (1..=MOST_VALUES).contains(limit))
                .ok_or_else(|| invalid("limit"))?,
        };
        Ok(Self {
            field: text("field").ok_or_else(|| invalid("field"))?,
            contains: text("contains").unwrap_or_default().to_lowercase(),
            limit,
            ticket: text("session"),
        })
    }

    /// The column of the field and its values that are asked for, which `person` may see.
    fn found(&self, laboratory: &Laboratory, person: &str) -> Result<Values, Problem> {
        let dataset = self.field.split('.').next().unwrap_or_default();
        let hidden = laboratory.case().hidden_from(person);
        let is_hidden = hidden
            .iter()
            .any(|name| *name == self.field || name == dataset);
        let (column, every) = model::members_of(&self.field)
            .filter(|_| !is_hidden)
            .ok_or_else(|| Problem::of("ACC_DIS_NOT_FOUND"))?;
        let rows = every
            .into_iter()
            .filter(|cell| match cell {
                Cell::Text(text) => text.to_lowercase().contains(&self.contains),
                _ => false,
            })
            .take(self.limit)
            .map(|cell| vec![cell])
            .collect();
        Ok(([column], rows))
    }
}

/// The column of a field and a row for each of its values.
type Values = ([Column; 1], Vec<Vec<Cell>>);

/// The values of a field with a short list of members, computed when they are asked for.
///
/// # Errors
///
/// The error of Accipiter for a wrong request, a field the person does not have or one without a
/// list; that of a query the fixtures do not have for a filter.
pub(crate) fn values(laboratory: &Laboratory, call: &Call) -> Result<Answer, Problem> {
    let wanted = Wanted::read(&call.body)?;
    let session = call.session(laboratory, wanted.ticket.as_deref())?;
    let (columns, rows) = wanted.found(laboratory, &call.person)?;
    let built = Built::of(&columns, &rows).map_err(|_| Problem::of("ACC_INTERNAL"))?;
    let current = laboratory.current();
    let now = instant::now();
    let asked_at = instant::with_microseconds(now);
    let delivery = Delivery {
        call,
        session: session.as_ref(),
        pinned: session.as_ref().map_or(&current, |session| &session.pinned),
        time_zone: TIME_ZONE,
        computed_at: now,
        is_cached: false,
        reference_time: session
            .as_ref()
            .map_or(&asked_at, |session| &session.reference_time),
        columns: &model::meaning_of(&columns).to_string(),
        rows: built.rows,
        fingerprint: &built.fingerprint,
    };
    let receipt = delivery.signed(laboratory, false)?;
    let parsed = |text: &str| serde_json::from_str(text).unwrap_or(Value::Null);
    Ok(Answer::document(json!({
        "contract": "accipiter.result",
        "contract_version": "1.1.0",
        "request_id": call.request_id,
        "columns": parsed(&built.columns),
        "rows": parsed(&built.json_rows.unwrap_or_default()),
        "receipt": receipt,
        "may_have_more": built.rows == wanted.limit,
    })))
}

/// The freshness of the datasets of the person of `call`.
pub(crate) fn freshness(laboratory: &Laboratory, call: &Call) -> Answer {
    let hidden = laboratory.case().hidden_from(&call.person);
    let current = laboratory.current();
    let catalog = model::catalog(&current.model, &hidden);
    let since = u64::try_from(dates::days_since_epoch(2026, 11, 28)).unwrap_or(0) * 86_400;
    // The data are of 05:40 of that day (`DATA_AS_OF`).
    let age = instant::now().as_secs().saturating_sub(since + 20_400);
    let datasets = catalog["datasets"].as_array().into_iter().flatten();
    let entries: Vec<Value> = datasets
        .map(|dataset| {
            json!({
                "dataset": dataset["reference"],
                "data_as_of": DATA_AS_OF,
                "target_seconds": null,
                "age_seconds": age,
                "meets_target": null,
                "status": "healthy",
            })
        })
        .collect();
    Answer::document(json!({
        "publication": {"manifest_id": current.manifest_id, "published_at": PUBLISHED_AT},
        "datasets": entries,
    }))
}
