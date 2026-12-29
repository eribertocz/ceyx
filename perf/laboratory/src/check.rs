//! What a case may not ask: something that would do nothing, or that would make the laboratory
//! lie. A case is refused with the reason, so that no test passes without its failure.

use std::collections::BTreeSet;

use crate::case::{Case, Failure, Fault, Refusal};
use crate::instant;
use crate::operation::Operation;
use crate::problem::Problem;

/// The most keys a case may turn to.
const MOST_KEYS: usize = 100;

/// What the laboratory has that a case may name.
pub(crate) struct Known {
    /// The names of the questions of the fixtures in use.
    pub(crate) questions: BTreeSet<String>,
    /// The references of the catalog: the datasets, the fields and the metrics.
    pub(crate) references: BTreeSet<String>,
}

impl Known {
    /// Says why `case` cannot be taken while `published` receipt keys are.
    pub(crate) fn check(&self, case: &Case, published: usize) -> Result<(), String> {
        for failure in &case.failures {
            self.check_failure(failure)?;
        }
        for name in case.people.values().flat_map(|person| &person.hidden) {
            if !self.references.contains(name) {
                return Err(format!("the catalog has no {name} to hide"));
            }
        }
        let answers_none = |operation: &&Operation| !operation.answers_a_document();
        if let Some(operation) = case.members.keys().find(answers_none) {
            return Err(format!("{operation:?} has no document to add members to"));
        }
        let last = published - 1;
        let key = case.receipt_key.unwrap_or(last);
        if key < last {
            return Err(format!(
                "the receipt key {key} was replaced and signs no more"
            ));
        }
        if key >= MOST_KEYS {
            return Err(format!("there is no receipt key {key}"));
        }
        for (revoked, from) in &case.revoked_receipt_keys {
            if *revoked > key || !instant::is_instant(from) {
                return Err(format!(
                    "the receipt key {revoked} cannot be revoked from {from}"
                ));
            }
        }
        Ok(())
    }

    /// Says why `failure` could never happen.
    fn check_failure(&self, failure: &Failure) -> Result<(), String> {
        let operation = failure.operation;
        if failure.times == Some(0) {
            return Err("a failure that happens 0 times".to_owned());
        }
        if failure.person.is_some() && !operation.needs_token() {
            return Err(format!("{operation:?} is asked by nobody in particular"));
        }
        if let Some(question) = &failure.question {
            if operation != Operation::Query {
                return Err(format!("{operation:?} asks no question"));
            }
            if !self.questions.contains(question) {
                return Err(format!("no fixture in use has the question {question}"));
            }
        }
        match &failure.fault {
            Fault::WrongSignature | Fault::ChangedValue if operation != Operation::Query => Err(
                format!("only query has a wrong signature or a changed value, not {operation:?}"),
            ),
            Fault::Cut | Fault::Silence(_) if !operation.answers_a_body() => {
                Err(format!("the answer of {operation:?} has no middle"))
            }
            Fault::Silence(0) | Fault::Slow(0) => Err("a wait of 0 milliseconds".to_owned()),
            Fault::Refusal(refusal) => check_refusal(refusal),
            _ => Ok(()),
        }
    }
}

/// Says why `refusal` is no error to answer.
fn check_refusal(refusal: &Refusal) -> Result<(), String> {
    let code = &refusal.code;
    let is_known = Problem::registered(code).is_some();
    if !is_known && (refusal.class.is_none() || refusal.status.is_none()) {
        return Err(format!("nobody knows {code}: say its class and its status"));
    }
    if is_known && refusal.class.is_some() {
        return Err(format!("the class of {code} is that of the registry"));
    }
    if let Some(class) = refusal
        .class
        .as_ref()
        .filter(|class| !Problem::is_class(class))
    {
        return Err(format!("Accipiter has no class {class}"));
    }
    match refusal.status {
        Some(status) if !(400..600).contains(&status) => {
            Err(format!("the status {status} is not that of an error"))
        }
        _ => Ok(()),
    }
}
