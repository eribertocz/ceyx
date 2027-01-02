//! `GET /me`: the person's own record with the step of its sequence as its `ETag` (CON-46.1),
//! or the record sign-in would write for a person with no record (CON-46.5); of its favorites
//! and pinned items, and of the dashboards opened last, only those the person may see (CON-19.4).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Date, PersonContract, PersonDocument, PersonPersonIdentity, PersonPreferences, write_person,
};
use ceyx_http_server::{Reply, ReplyBody, RequestHead, Status};
use ceyx_index::session::SessionPerson;
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::person::{HeldPerson, read_person};
use ceyx_storage::sequence::SequenceName;

use super::routes::MeRoutes;
use super::seen::Seer;

/// The prefix of the sequence of a person's record (STO-2.3).
const PEOPLE: &str = "people/";

/// The version of `ceyx.person` written (CON-19.5).
const RECORD_VERSION: &str = "1.0.0";

/// The characters of a day, `YYYY-MM-DD`, at the start of an instant as Ceyx writes it.
const DAY_CHARACTERS: usize = 10;

impl MeRoutes<'_, '_> {
    /// The reply to `GET /me` of the request `head`.
    pub(super) async fn read(&self, head: &RequestHead) -> Reply {
        self.read_record(head).await.unwrap_or_else(Reply::failure)
    }

    /// The record of the person of the session of `head`, and its state.
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session (SGN-4.5); the failure of storage.
    async fn read_record(&self, head: &RequestHead) -> Result<Reply, Failure> {
        let session = self.session_of(head).await?;
        let sequence = person_sequence(&session.record().entry.person)?;
        let stored = read_person(self.store, &sequence).await?;
        let record = record_or_first(&stored, session.record())?;
        let received = self.received(&Seer::of(session.record()), &record).await?;
        Ok(person_reply(&received, state_of(&stored)))
    }
}

/// The name of the sequence of the record of `person` (STO-2.3), as sign-in names it: `people/`
/// and the 64 lowercase hexadecimal digits of the SHA-256 of the issuer, one line feed and the
/// subject, in UTF-8.
///
/// # Errors
///
/// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
pub(super) fn person_sequence(person: &SessionPerson) -> Result<SequenceName, Failure> {
    let pair = format!("{}\n{}", person.issuer(), person.subject());
    let digest = ceyx_crypto::sha256(pair.as_bytes());
    SequenceName::new(&format!("{PEOPLE}{}", hexadecimal(&digest)))
}

/// The state of `held`: the number of the last step of its sequence, 0 when it has none
/// (CON-46.1).
pub(super) fn state_of(held: &HeldPerson) -> u64 {
    held.last().map_or(0, |step| step.number().get())
}

/// The record of `held`, or, when there is none, the record sign-in would write for the
/// session `session` (CON-46.5): its person, `last_sign_in` the UTC day it started, empty
/// `preferences`, and nothing else, since a session keeps no name and no e-mail (SGN-4.2).
///
/// # Errors
///
/// [`Failure::internal`] when the day the session started is outside the years Ceyx writes.
pub(super) fn record_or_first(
    held: &HeldPerson,
    session: &SessionRecord,
) -> Result<PersonDocument, Failure> {
    if let Some(record) = held.record() {
        return Ok(record.clone());
    }
    let entry = &session.entry;
    let last_sign_in = entry
        .started
        .rfc3339()
        .and_then(|instant| instant.get(..DAY_CHARACTERS).and_then(Date::parse))
        .ok_or_else(Failure::internal)?;
    Ok(PersonDocument {
        contract: PersonContract::CeyxPerson,
        contract_version: RECORD_VERSION.to_owned(),
        email: None,
        favorites: None,
        id: PersonPersonIdentity {
            issuer: entry.person.issuer().to_owned(),
            subject: entry.person.subject().to_owned(),
        },
        last_sign_in,
        name: None,
        pinned: None,
        preferences: empty_preferences(),
        recent: None,
    })
}

/// The answer 200 with `record`, in canonical form, and `state` as its `ETag` (CON-46.1).
pub(super) fn person_reply(record: &PersonDocument, state: u64) -> Reply {
    let bytes = canonical_bytes(&write_person(record));
    Reply::new(Status::Ok, ReplyBody::Json(bytes)).with_entity_tag(state)
}

/// Preferences with no member: every one at its default (CON-19.6).
const fn empty_preferences() -> PersonPreferences {
    PersonPreferences {
        default_navigation: None,
        density: None,
        editor: None,
        formats: None,
        high_contrast: None,
        language: None,
        navigation: None,
        patterns: None,
        reduced_motion: None,
        shortcuts: None,
        side_bar: None,
        theme: None,
    }
}

/// The lowercase hexadecimal digits of `bytes`.
pub(super) fn hexadecimal(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| {
            [
                char::from(DIGITS[usize::from(byte >> 4)]),
                char::from(DIGITS[usize::from(byte & 0x0f)]),
            ]
        })
        .collect()
}
