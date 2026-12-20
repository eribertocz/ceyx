//! The tests of the person record as a sequence (CON-19.9, CON-19.10), with the fake store of
//! the sequences, one file per part: reading, changing, forgetting (CON-61), the limits, and the
//! `open_groups` kept from 0.1.0 (CON-1.15).

mod change;
mod forgotten;
mod limits;
mod open_groups;
mod read;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{
    Date, PersonContract, PersonDocument, PersonPersonIdentity, PersonPreferences, Uuid,
};

use crate::sequence::{SequenceName, StepWriter};
use crate::store::ObjectStore;

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// The clock and randomness ports and the feed identity of one test server.
pub(super) struct Ports {
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The feed identity.
    server: Uuid,
}

impl Ports {
    /// The ports of server `seed`.
    pub(super) fn new(seed: u32) -> Self {
        let bytes = (0..20_000_u32)
            .map(|index| u8::try_from((index * 7 + seed * 13) % 251).unwrap())
            .collect();
        Self {
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{seed:012}")).unwrap(),
        }
    }

    /// The writer of this server on `store`.
    pub(super) fn writer<'a>(&'a self, store: &'a dyn ObjectStore) -> StepWriter<'a> {
        StepWriter {
            store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: self.server.clone(),
        }
    }
}

/// The sequence of the record of the invented person of these tests.
pub(super) fn person_sequence() -> SequenceName {
    SequenceName::new("people/p_0001").unwrap()
}

/// The identifier `text`.
pub(super) fn identifier(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// `count` distinct identifiers that start with `prefix`.
pub(super) fn identifiers(prefix: &str, count: usize) -> Vec<Identifier> {
    (0..count)
        .map(|index| identifier(&format!("{prefix}_{index:04}")))
        .collect()
}

/// Preferences that set nothing: every one at its default (CON-19.6).
pub(super) const fn no_preferences() -> PersonPreferences {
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

/// The record of an invented person at their first sign-in: no preference set.
pub(super) fn first_record() -> PersonDocument {
    PersonDocument {
        contract: PersonContract::CeyxPerson,
        contract_version: "1.0.0".to_owned(),
        email: None,
        favorites: None,
        id: PersonPersonIdentity {
            issuer: "https://login.example.invalid/tenant".to_owned(),
            subject: "person-0001".to_owned(),
        },
        last_sign_in: Date::parse("2026-12-10").unwrap(),
        name: None,
        pinned: None,
        preferences: no_preferences(),
        recent: None,
    }
}
