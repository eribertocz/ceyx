//! The errors of the laboratory, each with the class, the status and the message Accipiter
//! publishes for its code (Accipiter ERR-1, ERR-3).

use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::{Map, Value, json};

/// The registry of codes of Accipiter 0.9.0, from its `spec/reference/error-codes.md` and the
/// messages of its ERR-1.10. A code that only its audit log receives is not in it.
const REGISTRY: &str = include_str!("../accipiter/error-codes.json");

/// The version of Accipiter that brings the batch, whose form it has not published yet.
const BATCH_VERSION: &str = "0.11.0";

/// The seconds an error of the class `unavailable` asks to wait (Accipiter ERR-2.4).
const UNAVAILABLE_WAIT: u64 = 30;

/// The seconds an error of the class `rate_limited` asks to wait when no rule says how many.
const RATE_WAIT: u64 = 1;

/// The message of a code whose version Accipiter has not brought yet.
const NO_MESSAGE: &str = "Accipiter has not published the message of this code.";

/// A code of the registry.
#[derive(Clone, Debug, Deserialize)]
struct Registered {
    /// The code.
    code: String,
    /// Its class.
    class: String,
    /// Its status in HTTP.
    status: u16,
    /// Its message; none when Accipiter has not published it yet.
    message: Option<String>,
}

/// The codes, read once.
static CODES: LazyLock<Vec<Registered>> =
    LazyLock::new(|| serde_json::from_str(REGISTRY).unwrap_or_default());

/// An error to answer.
#[derive(Clone, Debug)]
pub(crate) struct Problem {
    /// Its status in HTTP.
    pub(crate) status: u16,
    /// Its members but the identifier of the request.
    members: Map<String, Value>,
}

impl Problem {
    /// The error `code` of Accipiter's registry; `ACC_INTERNAL` for a code it does not have.
    pub(crate) fn of(code: &str) -> Self {
        Self::registered(code).unwrap_or_else(|| {
            Self::written(code, "internal", 500, "An unexpected error occurred.")
        })
    }

    /// The error `code` of Accipiter's registry, if it has it.
    pub(crate) fn registered(code: &str) -> Option<Self> {
        let known = CODES.iter().find(|known| known.code == code)?;
        let message = known.message.as_deref().unwrap_or(NO_MESSAGE);
        Some(Self::written(code, &known.class, known.status, message))
    }

    /// Whether Accipiter has the class `class` of errors.
    pub(crate) fn is_class(class: &str) -> bool {
        // The class of the diagnostics of Menura, whose codes the registry does not have.
        class == "invalid_query" || CODES.iter().any(|known| known.class == class)
    }

    /// An error with a code, a class, a status and a message of its own.
    pub(crate) fn written(code: &str, class: &str, status: u16, message: &str) -> Self {
        let source = if code.starts_with("ACC_") {
            "accipiter"
        } else {
            "menura"
        };
        let mut members = Map::new();
        for (name, value) in [
            ("contract", json!("accipiter.error")),
            ("contract_version", json!("1.0.0")),
            ("type", json!(format!("urn:accipiter:error:{code}"))),
            ("title", json!(message)),
            ("status", json!(status)),
            ("code", json!(code)),
            ("class", json!(class)),
            ("source", json!(source)),
            ("message", json!(message)),
        ] {
            members.insert(name.to_owned(), value);
        }
        let problem = Self { status, members };
        match class {
            "rate_limited" => problem.after(RATE_WAIT),
            "unavailable" => problem.after(UNAVAILABLE_WAIT),
            _ => problem,
        }
    }

    /// The error of a function that Accipiter brings in a later version (Accipiter API-2.11).
    pub(crate) fn later(operation: &str) -> Self {
        Self::of("ACC_NOT_YET_AVAILABLE")
            .with("operation", json!(operation))
            .with("available_in", json!(BATCH_VERSION))
    }

    /// The error of a query the fixtures do not have: a compilation error of Menura, whose
    /// message says what happened. A result is never invented.
    pub(crate) fn unknown_query() -> Self {
        let message = "The fixtures of the laboratory have no result for this query.";
        Self::written("E_NAME_NOT_FOUND", "invalid_query", 422, message)
            .with("location", json!("/query"))
    }

    /// The error of a time zone that is none of those the laboratory knows, as Menura says it
    /// (Menura QRY-2).
    pub(crate) fn unknown_time_zone() -> Self {
        Self::written("EQRY-02", "invalid_query", 422, "Unknown time zone")
            .with("location", json!("/time_zone"))
    }

    /// The error of a request whose member at `location` is wrong.
    pub(crate) fn malformed(location: &str) -> Self {
        Self::of("ACC_REC_REQUEST_MALFORMED").with("location", json!(location))
    }

    /// The error, which asks to wait `seconds`.
    pub(crate) fn after(self, seconds: u64) -> Self {
        self.with("retry_after_seconds", json!(seconds))
    }

    /// The error, answered with another status.
    pub(crate) fn answering(mut self, status: u16) -> Self {
        self.status = status;
        self.with("status", json!(status))
    }

    /// The error with the member `name`.
    pub(crate) fn with(mut self, name: &str, value: Value) -> Self {
        self.members.insert(name.to_owned(), value);
        self
    }

    /// The document of the error of the request `request_id`.
    pub(crate) fn document(&self, request_id: &str) -> Value {
        let mut members = self.members.clone();
        members.insert("request_id".to_owned(), json!(request_id));
        Value::Object(members)
    }
}
