//! The keys of 0.2.0 about sign-in and people: the tables `identity`, `roles`, `session`,
//! `sign_in` and `keys` (CFG-3), with the rules of CFG-1.9 and CFG-3.11 over them.

use super::spec;
use crate::configuration::Configuration;
use crate::duration::{Duration, DurationUnit};
use crate::finding::{ConfigurationCode, Finding};
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};

/// The table of the issuer of people (CFG-3.1 to CFG-3.6, CFG-3.25).
pub(crate) const IDENTITY: &str = "identity";
/// The keys `identity` requires when it is written, in byte order (CFG-1.9, rule 1).
pub(super) const IDENTITY_REQUIRED: [&str; 2] = ["client_id", "issuer"];
/// The table of the keys of Ceyx (CFG-3.24).
pub(super) const KEYS: &str = "keys";
/// The keys `keys` requires when it is written (CFG-1.9, rule 1).
pub(super) const KEYS_REQUIRED: [&str; 1] = ["sessions"];
/// The signature algorithms of an ID token, in their order (CFG-3.3, SGN-2.3).
const ALGORITHMS: [&str; 4] = ["RS256", "PS256", "ES256", "EdDSA"];
/// The ways Ceyx proves itself to the issuer (CFG-1.9, rule 2).
pub(super) const CLIENT_PROOFS: [&str; 2] = ["client_secret", "client_key"];
/// The most groups of a role (CFG-3.7).
const MOST_ROLE_GROUPS: u32 = 1_000;
/// The most keys of `keys.sessions` (CFG-3.24).
const MOST_SESSION_KEYS: u32 = 4;

/// The key `key` of `table`.
fn path(table: &'static str, key: &'static str) -> KeyPath {
    KeyPath::known(table, key)
}

/// A key of the kind `kind` with no default, and never required by CFG-1.3.
fn optional(table: &'static str, key: &'static str, kind: ValueKind) -> KeySpec {
    spec(path(table, key), kind, KeyDefault::Optional)
}

/// The text of 1 to 64 characters (CFG-1.7).
const fn text() -> ValueKind {
    ValueKind::Text { least: 1, most: 64 }
}

/// The keys of `identity` (CFG-3.1 to CFG-3.6, CFG-3.25), which from 0.4.0 are keys of each
/// issuer entry (REL-3.4).
pub(crate) fn identity_keys() -> Vec<KeySpec> {
    let words = |words: &[&'static str]| words.iter().copied().map(Value::Choice).collect();
    vec![
        spec(
            path(IDENTITY, "issuer"),
            ValueKind::Issuer,
            KeyDefault::Required,
        ),
        spec(path(IDENTITY, "client_id"), text(), KeyDefault::Required),
        optional(IDENTITY, "client_secret", ValueKind::Secret),
        optional(IDENTITY, "client_key", ValueKind::Secret),
        spec(
            path(IDENTITY, "algorithms"),
            ValueKind::Subset(&ALGORITHMS),
            KeyDefault::Constant(Value::List(words(&ALGORITHMS))),
        ),
        spec(
            path(IDENTITY, "logout_hint"),
            ValueKind::Boolean,
            KeyDefault::Constant(Value::Boolean(false)),
        ),
        spec(
            path(IDENTITY, "groups_claim"),
            text(),
            KeyDefault::Constant(Value::Text("groups".to_owned())),
        ),
        spec(
            path(IDENTITY, "groups_from"),
            ValueKind::Choice(&["id_token", "userinfo"]),
            KeyDefault::Constant(Value::Choice("id_token")),
        ),
    ]
}

/// The keys of `roles` (CFG-3.7): lists of groups, left out empty, written with at least one
/// group (CFG-1.7, SGN-2.1).
pub(super) fn role_keys() -> Vec<KeySpec> {
    ["administrators", "authors", "readers"]
        .into_iter()
        .map(|key| {
            spec(
                path("roles", key),
                ValueKind::List {
                    item: Box::new(ValueKind::Text {
                        least: 1,
                        most: 256,
                    }),
                    least: 1,
                    most: MOST_ROLE_GROUPS,
                },
                KeyDefault::Constant(Value::List(Vec::new())),
            )
        })
        .collect()
}

/// The keys of `session` and `sign_in` (CFG-3.10 to CFG-3.13, CFG-3.15 to CFG-3.17).
pub(super) fn session_keys() -> Vec<KeySpec> {
    use DurationUnit::{Days, Hours, Minutes, Seconds};
    let of = Duration::whole;
    let duration = |table, key, (least, most), default| {
        spec(
            path(table, key),
            ValueKind::Duration { least, most },
            KeyDefault::Constant(Value::Duration(default)),
        )
    };
    let integer = |key, least, most, default| {
        spec(
            path("sign_in", key),
            ValueKind::Integer { least, most },
            KeyDefault::Constant(Value::Integer(default)),
        )
    };
    vec![
        duration(
            "session",
            "idle",
            (of(5, Minutes), of(24, Hours)),
            of(2, Hours),
        ),
        duration(
            "session",
            "longest",
            (of(1, Hours), of(7, Days)),
            of(12, Hours),
        ),
        duration(
            "session",
            "warn_idle",
            (of(20, Seconds), of(10, Minutes)),
            of(2, Minutes),
        ),
        duration(
            "session",
            "warn_longest",
            (of(1, Minutes), of(30, Minutes)),
            of(5, Minutes),
        ),
        duration(
            "sign_in",
            "attempt_life",
            (of(2, Minutes), of(30, Minutes)),
            of(10, Minutes),
        ),
        integer("starts_per_address", 5, 1_000, 20),
        integer("pending_attempts", 1_000, 1_000_000, 10_000),
    ]
}

/// The keys of `keys` (CFG-3.24): `keys.sessions`, 1 to 4 secrets.
pub(super) fn key_keys() -> Vec<KeySpec> {
    vec![spec(
        path(KEYS, "sessions"),
        ValueKind::List {
            item: Box::new(ValueKind::Secret),
            least: 1,
            most: MOST_SESSION_KEYS,
        },
        KeyDefault::Required,
    )]
}

/// Rule 2 of CFG-1.9: with the table `identity`, exactly one of `identity.client_secret` and
/// `identity.client_key` is written.
pub(super) fn one_client_proof(configuration: &Configuration) -> Vec<Finding> {
    let written = CLIENT_PROOFS
        .into_iter()
        .filter(|key| configuration.is_written(&path(IDENTITY, key)))
        .count();
    if configuration.is_table_written(IDENTITY) && written != 1 {
        vec![Finding::new(
            ConfigurationCode::ConfigInvalid,
            pointer(&[IDENTITY]),
            CLIENT_PROOFS.map(str::to_owned).to_vec(),
        )]
    } else {
        Vec::new()
    }
}

/// CFG-3.11: `session.longest` is not under `session.idle`.
pub(super) fn longest_not_under_idle(configuration: &Configuration) -> Vec<Finding> {
    let longest = path("session", "longest");
    let idle = configuration.duration(&path("session", "idle"));
    match (configuration.duration(&longest), idle) {
        (Some(longest_value), Some(idle)) if longest_value < idle => {
            vec![Finding::invalid(&longest, Vec::new())]
        }
        _ => Vec::new(),
    }
}
