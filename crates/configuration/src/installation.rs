//! The registries of keys of the versions: 0.1.0, the tables `observability` (CFG-2.9) and
//! `storage` (CFG-5) and the rules over several keys of CFG-1.8; 0.2.0, which adds the keys of
//! `server`, `content` and `people` and the rules of CFG-1.9; 0.3.0, which adds the keys of
//! `library`; 0.4.0, which changes them as `delivery` says; 0.5.0, which adds those of `figures`.

mod content;
mod delivery;
mod figures;
mod library;
mod people;
mod server;
mod storage;

use crate::configuration::Configuration;
use crate::finding::{ConfigurationCode, Finding};
use crate::forms::Destination;
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::registry::{CrossRule, Registry};

pub(crate) use people::{IDENTITY, identity_keys};
use storage::{
    STORAGE, complete_storage, folder_has_no_object_storage_key, object_storage_has_a_bucket,
    one_kind_of_storage, storage_bounded_keys, storage_is_written, storage_keys,
};

/// The table of observability (CFG-2.9).
const OBSERVABILITY: &str = "observability";

impl Registry {
    /// The registry of this version of Ceyx, 0.1.0: the keys of CFG-2.9 and CFG-5, the rules
    /// of CFG-1.8 in their order, and the table `storage` required. Each other table of CFG-2
    /// to CFG-9 enters with the version that uses it.
    ///
    /// ```
    /// use ceyx_configuration::Registry;
    ///
    /// let registry = Registry::installation();
    /// assert_eq!(registry.required_tables(), ["storage"]);
    /// assert!(registry.keys().iter().any(|key| key.path.as_str() == "storage.bucket"));
    /// ```
    #[must_use]
    pub fn installation() -> Self {
        let mut keys = [observability_keys(), storage_keys(), storage_bounded_keys()].concat();
        keys.sort_by(|first, second| first.path.cmp(&second.path));
        Self::of_version(
            keys,
            vec![
                storage_is_written,
                one_kind_of_storage,
                object_storage_has_a_bucket,
                folder_has_no_object_storage_key,
            ],
            vec![complete_storage],
            vec![STORAGE],
        )
    }

    /// The registry of 0.2.0: that of 0.1.0 with the keys of CFG-2.1 to CFG-2.4, CFG-2.10 to
    /// CFG-2.13, CFG-3.1 to CFG-3.7, CFG-3.10 to CFG-3.13, CFG-3.15 to CFG-3.17, CFG-3.24,
    /// CFG-3.25, CFG-4.2, CFG-7.6, CFG-7.19, CFG-9.1 to CFG-9.3 and CFG-9.5; the rules of
    /// CFG-1.8, then those of CFG-1.9 and CFG-3.11, in their order; and the tables `storage`,
    /// `server`, `identity`, `keys` and `accipiter` required. The rules that only Crypto can
    /// check, the key of the first certificate (CFG-2.14), are not in it.
    ///
    /// ```
    /// use ceyx_configuration::Registry;
    ///
    /// let registry = Registry::installation_0_2_0();
    /// assert_eq!(registry.required_tables(), ["accipiter", "identity", "keys", "server", "storage"]);
    /// assert!(registry.keys().iter().any(|key| key.path.as_str() == "identity.issuer"));
    /// ```
    #[must_use]
    pub fn installation_0_2_0() -> Self {
        Self::of_version(
            sorted(keys_of_0_2_0()),
            cross_rules_with(
                tables_of_0_2_0_are_written,
                people::one_client_proof,
                server::development_is_local,
            ),
            vec![complete_storage],
            required_tables_of_0_2_0(),
        )
    }
}

/// The keys of 0.2.0, in no order.
pub(super) fn keys_of_0_2_0() -> Vec<KeySpec> {
    [
        observability_keys(),
        storage_keys(),
        storage_bounded_keys(),
        server::server_keys(),
        people::identity_keys(),
        people::role_keys(),
        people::session_keys(),
        people::key_keys(),
        content::accipiter_and_limit_keys(),
        content::content_keys(),
    ]
    .concat()
}

/// `keys` ordered by path.
fn sorted(mut keys: Vec<KeySpec>) -> Vec<KeySpec> {
    keys.sort_by(|first, second| first.path.cmp(&second.path));
    keys
}

/// The tables the file of 0.2.0 must hold, in byte order (CFG-1.8, CFG-1.9).
fn required_tables_of_0_2_0() -> Vec<&'static str> {
    let mut required_tables = vec![
        STORAGE,
        server::SERVER,
        people::IDENTITY,
        people::KEYS,
        content::ACCIPITER,
    ];
    required_tables.sort_unstable();
    required_tables
}

/// The rules of CFG-1.8, then those of CFG-1.9 and CFG-3.11, in their order; what changes from
/// a version to another is given: `required_tables`, `client_proof` and `development`, the rules
/// 1, 2 and 4 of CFG-1.9.
fn cross_rules_with(
    required_tables: CrossRule,
    client_proof: CrossRule,
    development: CrossRule,
) -> Vec<CrossRule> {
    vec![
        storage_is_written,
        one_kind_of_storage,
        object_storage_has_a_bucket,
        folder_has_no_object_storage_key,
        required_tables,
        client_proof,
        server::address_is_https_outside_development,
        development,
        people::longest_not_under_idle,
    ]
}

/// Rule 1 of CFG-1.9: the tables `server`, `identity`, `keys` and `accipiter` are required;
/// each missing one is a finding at its table, accepting its required keys.
fn tables_of_0_2_0_are_written(configuration: &Configuration) -> Vec<Finding> {
    missing_tables(configuration, &tables_requiring(&people::KEYS_REQUIRED))
}

/// The four tables of rule 1 of CFG-1.9 with the keys each requires up to 0.3.0, the table
/// `keys` requiring `keys_required`.
const fn tables_requiring<'keys>(
    keys_required: &'keys [&'keys str],
) -> [(&'static str, &'keys [&'keys str]); 4] {
    [
        (server::SERVER, &server::REQUIRED),
        (people::IDENTITY, &people::IDENTITY_REQUIRED),
        (people::KEYS, keys_required),
        (content::ACCIPITER, &content::ACCIPITER_REQUIRED),
    ]
}

/// The findings of rule 1 of CFG-1.9: one at each of `tables` that is missing, accepting the
/// keys it requires.
fn missing_tables(
    configuration: &Configuration,
    tables: &[(&'static str, &[&str])],
) -> Vec<Finding> {
    tables
        .iter()
        .filter(|(table, _)| !configuration.is_table_written(table))
        .map(|(table, required)| {
            Finding::new(
                ConfigurationCode::ConfigInvalid,
                pointer(&[table]),
                required.iter().map(|key| (*key).to_owned()).collect(),
            )
        })
        .collect()
}

/// The key `path` of the kind `kind`, taking `default`.
const fn spec(path: KeyPath, kind: ValueKind, default: KeyDefault) -> KeySpec {
    KeySpec {
        path,
        kind,
        default,
    }
}

/// The keys of `observability` (CFG-2.9).
fn observability_keys() -> Vec<KeySpec> {
    let otlp = || ValueKind::Destination {
        standard_output: false,
    };
    vec![
        spec(
            KeyPath::known(OBSERVABILITY, "logs"),
            ValueKind::Destination {
                standard_output: true,
            },
            KeyDefault::Constant(Value::Destination(Destination::StandardOutput)),
        ),
        spec(
            KeyPath::known(OBSERVABILITY, "traces"),
            otlp(),
            KeyDefault::Optional,
        ),
        spec(
            KeyPath::known(OBSERVABILITY, "metrics"),
            otlp(),
            KeyDefault::Optional,
        ),
    ]
}
