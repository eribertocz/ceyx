//! The record of the person at sign-in (ROL-8.4, SGN-3.7, SGN-3.20): written after the roles,
//! in the sequence STO-2.3 names, only when it changes, read again when it changed meanwhile.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    Date, PersonContract, PersonDocument, PersonPersonIdentity, PersonPreferences,
};
use ceyx_crypto::sha256;
use ceyx_roles::{Groups, RoleGrants};
use ceyx_storage::person::{change_person, read_person};
use ceyx_storage::sequence::{SequenceName, StepWriter};

use super::person::{NoRoleAtSignIn, PersonIdentity, SignedInPerson, person_at_sign_in};
use super::validation::ValidatedIdToken;

/// The prefix of the sequence of a person's record (STO-2.3).
const PEOPLE: &str = "people/";

/// The version of `ceyx.person` written (CON-19.5).
const RECORD_VERSION: &str = "1.0.0";

/// The most times a record that changed meanwhile is read again (SGN-3.20).
const MOST_RETRIES: usize = 3;

/// The characters of a day, `YYYY-MM-DD`, at the start of an instant as Ceyx writes it.
const DAY_CHARACTERS: usize = 10;

/// The name of the sequence of the record of `identity` (STO-2.3): `people/` and the 64
/// lowercase hexadecimal digits of the SHA-256 of the issuer, one line feed and the subject,
/// in UTF-8, so that no subject is part of a name.
///
/// # Errors
///
/// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
pub fn person_sequence(identity: &PersonIdentity) -> Result<SequenceName, Failure> {
    let pair = format!("{}\n{}", identity.issuer(), identity.subject());
    SequenceName::new(&format!(
        "{PEOPLE}{}",
        hexadecimal(&sha256(pair.as_bytes()))
    ))
}

/// Signs in the person of the validated token `token`: works out their role from `groups` by
/// `grants` (SGN-3.8), then keeps their record with `writer` (SGN-3.20), before any session
/// exists. Someone who gets no role leaves no record.
///
/// The record holds what this sign-in brought: the name and e-mail of the token, each left out
/// when the token has none fit for display (SGN-3.7), and `last_sign_in`, the UTC day of the
/// clock of `writer`; everything else the person set is kept. No step is written when the
/// record would be equal to the one kept. When another change took the step after the record
/// read (`CYX_PERSON_STATE_CHANGED`), the record is read again and the change made on it, at
/// most 3 times.
///
/// # Errors
///
/// `CYX_SIGN_NO_ROLE` when no group gives a role (SGN-3.8); `CYX_PERSON_STATE_CHANGED` when the
/// record changed meanwhile a fourth time; any failure of storage, unchanged (SGN-1.2). There
/// is no session after any of them.
pub async fn sign_in_person(
    writer: &StepWriter<'_>,
    token: &ValidatedIdToken,
    groups: Groups,
    grants: &RoleGrants,
) -> Result<SignedInPerson, Failure> {
    let person = person_at_sign_in(token, groups, grants).map_err(NoRoleAtSignIn::failure)?;
    keep_record(writer, &person).await?;
    Ok(person)
}

/// Keeps the record of `person` at the UTC day of the clock of `writer` (SGN-3.20).
async fn keep_record(writer: &StepWriter<'_>, person: &SignedInPerson) -> Result<(), Failure> {
    let sequence = person_sequence(person.identity())?;
    let day = day_of(writer.clock.wall_time())?;
    let changed = Failure::new(ErrorCode::PERSON_STATE_CHANGED);
    for retry in 0..=MOST_RETRIES {
        let held = read_person(writer.store, &sequence).await?;
        let record = record_after(held.record(), person, &day);
        if held.record() == Some(&record) {
            return Ok(());
        }
        match change_person(writer, &sequence, &held, &record).await {
            Err(failure) if failure == changed && retry < MOST_RETRIES => {}
            outcome => return outcome.map(|_| ()),
        }
    }
    Err(changed)
}

/// The record of `person` after a sign-in on `day`, made on `kept`, the record kept before,
/// if any: the name and e-mail this sign-in brought, a claim left out removing its member, and
/// `last_sign_in` (SGN-3.7).
fn record_after(
    kept: Option<&PersonDocument>,
    person: &SignedInPerson,
    day: &Date,
) -> PersonDocument {
    let mut record = kept.cloned().unwrap_or_else(|| first_record(person, day));
    record.name = person.name().map(str::to_owned);
    record.email = person.email().map(str::to_owned);
    record.last_sign_in = day.clone();
    record
}

/// The first record of `person`, on `day`: no preference set, no favorite, pinned item or
/// recent (CON-19.5, CON-19.6).
fn first_record(person: &SignedInPerson, day: &Date) -> PersonDocument {
    let identity = person.identity();
    PersonDocument {
        contract: PersonContract::CeyxPerson,
        contract_version: RECORD_VERSION.to_owned(),
        email: None,
        favorites: None,
        id: PersonPersonIdentity {
            issuer: identity.issuer().to_owned(),
            subject: identity.subject().to_owned(),
        },
        last_sign_in: day.clone(),
        name: None,
        pinned: None,
        preferences: PersonPreferences {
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
        },
        recent: None,
    }
}

/// The UTC day of `now` (SGN-3.7).
///
/// # Errors
///
/// [`Failure::internal`] when `now` is outside the years Ceyx writes.
fn day_of(now: WallTime) -> Result<Date, Failure> {
    now.rfc3339()
        .and_then(|instant| instant.get(..DAY_CHARACTERS).and_then(Date::parse))
        .ok_or_else(Failure::internal)
}

/// The lowercase hexadecimal digits of `bytes`.
fn hexadecimal(bytes: &[u8]) -> String {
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
