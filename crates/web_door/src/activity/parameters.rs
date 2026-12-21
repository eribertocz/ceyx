//! The parameters of `GET /activity` (CON-15.15, CON-31.5): each at most once, each in its form.

use ceyx_activity_log::read::Delivered;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordActedOnKind, ActivityRecordOutcome,
    ActivityRecordPersonIdentity, Instant,
};

use crate::sign_in::query::percent_decoded;

/// The records a page holds by default (CON-31.3).
const DEFAULT_LIMIT: usize = 50;

/// The most records a page holds (CON-31.3, CON-15.14).
const MOST_LIMIT: usize = 200;

/// The parameters of a read of the log, each read in its form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Parameters {
    /// `person`: the person whose records are read.
    pub(super) person: Option<ActivityRecordPersonIdentity>,
    /// `object`: the kind and the identifier of the object.
    pub(super) object: Option<(ActivityRecordActedOnKind, String)>,
    /// `act`.
    pub(super) act: Option<ActivityRecordAct>,
    /// `outcome`, as a reader receives it.
    pub(super) outcome: Option<Delivered>,
    /// `from`, included.
    pub(super) from: Option<Instant>,
    /// `to`, excluded.
    pub(super) to: Option<Instant>,
    /// `after`: the cursor, not read yet.
    pub(super) after: Option<String>,
    /// `limit`: 50 when absent.
    pub(super) limit: usize,
}

/// The parameter that is unknown, repeated or outside its form: the name the error names in
/// `location.pointer` (CON-31.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InvalidParameter(pub(super) String);

impl Parameters {
    /// The parameters of the request target `target`, in the order they are written.
    ///
    /// # Errors
    ///
    /// The first parameter that is unknown, given twice, not decodable or outside its form.
    pub(super) fn read(target: &str) -> Result<Self, InvalidParameter> {
        let mut parameters = Self {
            limit: DEFAULT_LIMIT,
            ..Self::default()
        };
        let mut seen: Vec<&str> = Vec::new();
        let query = target.split_once('?').map_or("", |(_, query)| query);
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let invalid = || InvalidParameter(name.to_owned());
            if seen.contains(&name) {
                return Err(invalid());
            }
            seen.push(name);
            let value = percent_decoded(value).ok_or_else(invalid)?;
            parameters.take(name, &value).ok_or_else(invalid)?;
        }
        Ok(parameters)
    }

    /// Takes the parameter `name` of `value`; `None` when the name is unknown or the value is
    /// outside its form.
    fn take(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "person" => self.person = Some(person(value)?),
            "object" => self.object = Some(object(value)?),
            "act" => self.act = Some(ActivityRecordAct::from_text(value)?),
            "outcome" => self.outcome = Some(outcome(value)?),
            "from" => self.from = Some(Instant::parse(value)?),
            "to" => self.to = Some(Instant::parse(value)?),
            "after" => self.after = Some(value.to_owned()).filter(|after| !after.is_empty()),
            "limit" => self.limit = limit(value)?,
            _ => return None,
        }
        Some(())
    }

    /// The fixed form of every parameter but `after`, with `person` the person whose records
    /// are read: what the check value of a cursor covers (CON-31.1). Each value is written
    /// with its length, so no two sets of parameters have the same form.
    pub(super) fn checked_form(&self, person: Option<&ActivityRecordPersonIdentity>) -> Vec<u8> {
        let person = person.map(|person| format!("{} {}", person.issuer, person.subject));
        let object = self
            .object
            .as_ref()
            .map(|(kind, id)| format!("{}:{id}", kind.as_str()));
        let fields = [
            ("person", person),
            ("object", object),
            ("act", self.act.map(|act| act.as_str().to_owned())),
            (
                "outcome",
                self.outcome
                    .map(|outcome| outcome.outcome().as_str().to_owned()),
            ),
            (
                "from",
                self.from.as_ref().map(|from| from.as_str().to_owned()),
            ),
            ("to", self.to.as_ref().map(|to| to.as_str().to_owned())),
            ("limit", Some(self.limit.to_string())),
        ];
        let mut form = Vec::new();
        for (name, value) in fields {
            if let Some(value) = value {
                form.extend_from_slice(format!("{name}:{}:{value};", value.len()).as_bytes());
            }
        }
        form
    }
}

/// The person of `value`, `<issuer> <subject>`: both not empty.
fn person(value: &str) -> Option<ActivityRecordPersonIdentity> {
    let (issuer, subject) = value.split_once(' ')?;
    (!issuer.is_empty() && !subject.is_empty()).then(|| ActivityRecordPersonIdentity {
        issuer: issuer.to_owned(),
        subject: subject.to_owned(),
    })
}

/// The object of `value`, `<kind>:<id>`: a kind of the schema and an identifier not empty.
fn object(value: &str) -> Option<(ActivityRecordActedOnKind, String)> {
    let (kind, id) = value.split_once(':')?;
    let kind = ActivityRecordActedOnKind::from_text(kind)?;
    (!id.is_empty()).then(|| (kind, id.to_owned()))
}

/// The delivered outcome of `value`: never `attempted` (CON-15.7).
fn outcome(value: &str) -> Option<Delivered> {
    match ActivityRecordOutcome::from_text(value)? {
        ActivityRecordOutcome::Done => Some(Delivered::Done),
        ActivityRecordOutcome::NotDone => Some(Delivered::NotDone),
        ActivityRecordOutcome::Refused => Some(Delivered::Refused),
        ActivityRecordOutcome::Failed => Some(Delivered::Failed),
        ActivityRecordOutcome::Attempted => None,
    }
}

/// The limit of `value`: decimal digits without a leading zero, from 1 to 200 (CON-31.5).
fn limit(value: &str) -> Option<usize> {
    if value.starts_with('0') || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value
        .parse()
        .ok()
        .filter(|limit| (1..=MOST_LIMIT).contains(limit))
}
