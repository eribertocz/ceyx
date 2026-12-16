//! Reading the body of `PATCH /me`, `ceyx.person_change`, and answering its findings in the
//! order of CON-46.2.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Finding, JsonPointer, MaxDepth,
    MaxDocumentBytes, Node, Rejection, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{PersonChangeDocument, PersonPreferences, read_person_change};
use ceyx_http_server::Reply;
use ceyx_text::normalization::is_nfc;

/// The one version of `ceyx.person_change` this server reads.
const CHANGE_VERSION: &str = "1.0.0";

/// The most bytes of the body: the 4 MiB of every request body, since the contract sets no
/// smaller size (CON-26.3).
const MOST_CHANGE_BYTES: u64 = 4 * 1_024 * 1_024;

/// The greatest depth of the body: that of a step (CON-37.6), which holds the record.
const DEEPEST_CHANGE: u32 = 32;

/// The most entries of `navigation`, `side_bar.dashboards` and `shortcuts.map` (CON-19.6).
const MOST_ENTRIES: usize = 200;

/// The closed list of `formats` locales capabilities publish, in its order (DSG-4.12, CON-12).
pub(super) const LOCALES: [&str; 10] = [
    "es-ES", "es-MX", "es-AR", "es-BO", "es-CL", "es-CO", "es-PE", "es-US", "en-US", "en-GB",
];

/// Why the body of a change is refused (CON-46.2).
#[derive(Debug)]
pub(super) enum Refusal {
    /// Every finding of CON-1.19 answers.
    Findings(Rejection),
    /// One code of the person answers.
    Code(Failure),
}

impl Refusal {
    /// The error answer of the refusal.
    pub(super) fn reply(self) -> Reply {
        match self {
            Self::Findings(rejection) => Reply::rejection(rejection),
            Self::Code(failure) => Reply::failure(failure),
        }
    }
}

/// The change `bytes` hold, read strictly with its schema (CON-46.2).
///
/// # Errors
///
/// The refusal of its findings, in the order of CON-46.2: every finding of CON-1.19 when one is
/// outside `/person/preferences`, other than `CYX_CON_LIMIT` under `/person/favorites` or
/// `/person/pinned`; otherwise `CYX_PERSON_TOO_MANY` when one is `CYX_CON_LIMIT`; otherwise
/// `CYX_PERSON_PREFERENCE_INVALID`, which also answers a `formats` locale outside the closed
/// list of capabilities (CON-19.11).
pub(super) fn read_change(bytes: &[u8]) -> Result<PersonChangeDocument, Refusal> {
    let versions = [ContractVersion::parse(CHANGE_VERSION).ok_or_else(internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_CHANGE_BYTES).ok_or_else(internal)?,
        depth: MaxDepth::new(DEEPEST_CHANGE).ok_or_else(internal)?,
    };
    let read = read_document(
        bytes,
        ContractName::PersonChange,
        &versions,
        limits,
        &is_nfc,
    )
    .map_err(|rejection| refused(rejection, false))?;
    let change = read_person_change(&read)
        .map_err(|rejection| refused(rejection, has_too_many_entries(read.tree())))?;
    if !has_known_formats(&change.person.preferences) {
        return Err(person_failure(ErrorCode::PERSON_PREFERENCE_INVALID));
    }
    Ok(change)
}

/// The refusal of `rejection` in the order of CON-46.2; `too_many_entries` tells whether a map
/// of the preferences has more entries than allowed, which its schema refuses with
/// `CYX_CON_VALUE_INVALID`.
fn refused(rejection: Rejection, too_many_entries: bool) -> Refusal {
    let findings = rejection.findings().as_slice();
    if !findings.iter().all(is_answered_by_a_person_code) {
        return Refusal::Findings(rejection);
    }
    if too_many_entries
        || findings
            .iter()
            .any(|finding| finding.code() == ErrorCode::CON_LIMIT)
    {
        return person_failure(ErrorCode::PERSON_TOO_MANY);
    }
    person_failure(ErrorCode::PERSON_PREFERENCE_INVALID)
}

/// Whether `finding` is answered by a code of the person (CON-46.2): it is under
/// `/person/preferences`, or it is `CYX_CON_LIMIT` under `/person/favorites` or
/// `/person/pinned`.
fn is_answered_by_a_person_code(finding: &Finding) -> bool {
    let person = JsonPointer::root().property("person");
    let place = finding.place();
    let is_limit = finding.code() == ErrorCode::CON_LIMIT;
    is_within(place, &person.property("preferences"))
        || (is_limit
            && (is_within(place, &person.property("favorites"))
                || is_within(place, &person.property("pinned"))))
}

/// Whether `place` is `ancestor` or a place inside it.
fn is_within(place: &JsonPointer, ancestor: &JsonPointer) -> bool {
    place
        .as_str()
        .strip_prefix(ancestor.as_str())
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether a map of the preferences of the change `tree` has more entries than allowed:
/// `navigation`, `side_bar.dashboards` or `shortcuts.map` (CON-19.6, CON-46.2).
fn has_too_many_entries(tree: &Node) -> bool {
    let preferences = member(tree, "person").and_then(|person| member(person, "preferences"));
    let maps = [
        preferences.and_then(|preferences| member(preferences, "navigation")),
        preferences
            .and_then(|preferences| member(preferences, "side_bar"))
            .and_then(|side_bar| member(side_bar, "dashboards")),
        preferences
            .and_then(|preferences| member(preferences, "shortcuts"))
            .and_then(|shortcuts| member(shortcuts, "map")),
    ];
    maps.into_iter()
        .flatten()
        .any(|map| matches!(map, Node::Object(entries) if entries.len() > MOST_ENTRIES))
}

/// The member `name` of the object `node`, or `None`.
fn member<'node>(node: &'node Node, name: &str) -> Option<&'node Node> {
    let Node::Object(members) = node else {
        return None;
    };
    members
        .iter()
        .find(|(member_name, _)| member_name == name)
        .map(|(_, value)| value)
}

/// Whether the `formats` of `preferences`, when set, is in the closed list (DSG-4.12).
fn has_known_formats(preferences: &PersonPreferences) -> bool {
    preferences
        .formats
        .as_ref()
        .is_none_or(|formats| LOCALES.contains(&formats.as_str()))
}

/// The refusal of `code`.
const fn person_failure(code: ErrorCode) -> Refusal {
    Refusal::Code(Failure::new(code))
}

/// The refusal of a defect: the constants are always valid.
const fn internal() -> Refusal {
    Refusal::Code(Failure::internal())
}
