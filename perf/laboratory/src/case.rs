//! What a case asks of the laboratory: a JSON document sent to its control address. Everything
//! it does not name is as Accipiter is by default, and nothing fails. The page `perf/README.md`
//! describes each member.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::operation::Operation;
use crate::problem::Problem;

/// What a case asks.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Case {
    /// Whether nothing listens at the address of Accipiter.
    pub(crate) stopped: bool,
    /// Whether `/readyz` says "not ready".
    pub(crate) not_ready: bool,
    /// The version Accipiter says it has.
    pub(crate) accipiter_version: Option<String>,
    /// The active version of the model.
    pub(crate) model: Option<String>,
    /// The current publication.
    pub(crate) manifest_id: Option<String>,
    /// The limits of a person, in place of Accipiter's defaults.
    pub(crate) limits: Limits,
    /// The people the case knows, by the subject of their access token.
    pub(crate) people: BTreeMap<String, Person>,
    /// The test key that signs the receipts from now on, from 0; the one in force when absent.
    pub(crate) receipt_key: Option<usize>,
    /// The instant from which a receipt key is revoked, by its number.
    pub(crate) revoked_receipt_keys: BTreeMap<usize, String>,
    /// Members added to every document a function answers, or put in place of its own.
    pub(crate) members: BTreeMap<Operation, Map<String, Value>>,
    /// Members added to every receipt, or put in place of its own.
    pub(crate) receipt_members: Map<String, Value>,
    /// What goes wrong.
    pub(crate) failures: Vec<Failure>,
}

/// The limits of a person (Accipiter LIM-4, LIM-6).
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Limits {
    /// Seconds of a query.
    pub(crate) timeout_seconds: Option<u64>,
    /// Rows of a result.
    pub(crate) max_rows: Option<u64>,
    /// Bytes of a result.
    pub(crate) max_result_bytes: Option<u64>,
    /// Requests in any 60 seconds.
    pub(crate) requests_per_minute: Option<usize>,
    /// Requests at once.
    pub(crate) concurrent_requests: Option<usize>,
}

impl Limits {
    /// The requests in any 60 seconds that are admitted (Accipiter LIM-4.2).
    pub(crate) fn per_minute(&self) -> usize {
        self.requests_per_minute.unwrap_or(120)
    }

    /// The requests at once that are admitted (Accipiter LIM-4.3).
    pub(crate) fn at_once(&self) -> usize {
        self.concurrent_requests.unwrap_or(8)
    }
}

/// A person a case knows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Person {
    /// The access token expected of the person. When one person has one, any other token is
    /// refused.
    pub(crate) token: Option<String>,
    /// The references of what the catalog hides from the person.
    pub(crate) hidden: Vec<String>,
}

/// Something that goes wrong.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Failure {
    /// The function that fails.
    pub(crate) operation: Operation,
    /// The question that fails, by its name in the fixtures; any when absent.
    pub(crate) question: Option<String>,
    /// The person whose request fails; anybody when absent.
    pub(crate) person: Option<String>,
    /// How many requests fail; every one when absent.
    pub(crate) times: Option<u32>,
    /// What happens.
    pub(crate) fault: Fault,
}

/// What happens to a request that fails.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Fault {
    /// The receipt says it is signed by the key in force, and another one signed it.
    WrongSignature,
    /// One value of the result is not the one the receipt signs.
    ChangedValue,
    /// The answer is cut in the middle, without its end.
    Cut,
    /// The connection is closed without an answer.
    Unreachable,
    /// The answer starts this many milliseconds later.
    Slow(u64),
    /// The answer stops in the middle for this many milliseconds, and then goes on.
    Silence(u64),
    /// The request is refused with an error.
    Refusal(Refusal),
}

/// The error a request is refused with.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Refusal {
    /// The code. One that Accipiter's registry has needs nothing more.
    pub(crate) code: String,
    /// The seconds to wait, when the code has another number or none.
    retry_after_seconds: Option<u64>,
    /// The class of a code nobody knows.
    pub(crate) class: Option<String>,
    /// The status of a code nobody knows.
    pub(crate) status: Option<u16>,
}

impl Refusal {
    /// The error.
    pub(crate) fn problem(&self) -> Problem {
        let known = Problem::registered(&self.code).unwrap_or_else(|| {
            let class = self.class.as_deref().unwrap_or("internal");
            Problem::written(&self.code, class, 500, "An error of the case.")
        });
        let problem = match self.status {
            Some(status) => known.answering(status),
            None => known,
        };
        match self.retry_after_seconds {
            Some(seconds) => problem.after(seconds),
            None => problem,
        }
    }
}

/// Everything that happens to one request.
#[derive(Clone, Debug, Default)]
pub(crate) struct Faults {
    /// [`Fault::WrongSignature`].
    pub(crate) wrong_signature: bool,
    /// [`Fault::ChangedValue`].
    pub(crate) changed_value: bool,
    /// What happens in the middle of the answer.
    pub(crate) middle: Option<Middle>,
    /// How much later the answer starts.
    pub(crate) slow: Option<Duration>,
    /// What there is in place of the answer.
    pub(crate) instead: Option<Instead>,
}

/// What happens in the middle of an answer.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Middle {
    /// It ends there.
    Cut,
    /// Nothing is sent for a time.
    Silence(Duration),
}

/// What there is in place of an answer.
#[derive(Clone, Debug)]
pub(crate) enum Instead {
    /// The connection is closed.
    Nothing,
    /// An error.
    Refusal(Problem),
}

impl Case {
    /// What happens to a request of `operation` by `person` for the question of those names: each failure that
    /// names it, which then has one time less.
    pub(crate) fn faults(
        &mut self,
        operation: Operation,
        person: &str,
        question: &[String],
    ) -> Faults {
        let mut faults = Faults::default();
        for failure in &mut self.failures {
            if failure.operation != operation
                || failure.times == Some(0)
                || failure
                    .question
                    .as_ref()
                    .is_some_and(|name| !question.contains(name))
                || failure.person.as_ref().is_some_and(|name| name != person)
            {
                continue;
            }
            failure.times = failure.times.map(|times| times - 1);
            faults.add(&failure.fault);
        }
        faults
    }

    /// The references hidden from `person`.
    pub(crate) fn hidden_from(&self, person: &str) -> Vec<String> {
        self.people
            .get(person)
            .map(|person| person.hidden.clone())
            .unwrap_or_default()
    }
}

impl Faults {
    /// Adds `fault`.
    fn add(&mut self, fault: &Fault) {
        match fault {
            Fault::WrongSignature => self.wrong_signature = true,
            Fault::ChangedValue => self.changed_value = true,
            Fault::Cut => self.middle = Some(Middle::Cut),
            Fault::Silence(milliseconds) => {
                self.middle = Some(Middle::Silence(Duration::from_millis(*milliseconds)));
            }
            Fault::Slow(milliseconds) => self.slow = Some(Duration::from_millis(*milliseconds)),
            Fault::Unreachable => self.instead = Some(Instead::Nothing),
            Fault::Refusal(refusal) => self.instead = Some(Instead::Refusal(refusal.problem())),
        }
    }
}
