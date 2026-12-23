//! The registries of keys of the versions: 0.1.0, the tables `observability` (CFG-2.9) and
//! `storage` (CFG-5) and the rules over several keys of CFG-1.8; 0.2.0, which adds the keys of
//! `server`, `content` and `people` and the rules of CFG-1.9; 0.3.0, which adds the keys of
//! `library`; 0.4.0, which changes them as `delivery` says.

mod content;
mod delivery;
mod library;
mod people;
mod server;

use crate::configuration::Configuration;
use crate::duration::{Duration, DurationUnit};
use crate::finding::{ConfigurationCode, Finding};
use crate::forms::{Credentials, Destination};
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::registry::{CrossRule, Registry};

pub(crate) use people::{IDENTITY, identity_keys};

/// The table of storage (CFG-5).
const STORAGE: &str = "storage";
/// The table of observability (CFG-2.9).
const OBSERVABILITY: &str = "observability";
/// The keys of object storage, which a local folder does not take (CFG-1.8, rule 4).
const OBJECT_STORAGE: [&str; 7] = [
    "endpoint",
    "bucket",
    "prefix",
    "region",
    "addressing",
    "credentials",
    "token_service",
];
/// The region when `storage.region` is left out (CFG-5.3).
const DEFAULT_REGION: &str = "us-east-1";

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

/// The key `key` of `storage`.
fn storage(key: &'static str) -> KeyPath {
    KeyPath::known(STORAGE, key)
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

/// The keys of `storage` that choose and reach the storage (CFG-5.1 to CFG-5.5, CFG-5.10,
/// CFG-5.14).
fn storage_keys() -> Vec<KeySpec> {
    let text = |text: &str| KeyDefault::Constant(Value::Text(text.to_owned()));
    let choice = |word| KeyDefault::Constant(Value::Choice(word));
    vec![
        spec(storage("folder"), ValueKind::Path, KeyDefault::Optional),
        spec(
            storage("endpoint"),
            ValueKind::Address,
            KeyDefault::Optional,
        ),
        spec(storage("bucket"), ValueKind::Bucket, KeyDefault::Optional),
        spec(storage("prefix"), ValueKind::Prefix, text("")),
        spec(storage("region"), ValueKind::Region, text(DEFAULT_REGION)),
        spec(
            storage("addressing"),
            ValueKind::Choice(&["path", "virtual_host"]),
            choice("path"),
        ),
        spec(
            storage("credentials"),
            ValueKind::Credentials,
            KeyDefault::Constant(Value::Credentials(Credentials::Environment)),
        ),
        spec(
            storage("cleaning"),
            ValueKind::Choice(&["server", "command"]),
            choice("server"),
        ),
        spec(
            storage("token_service"),
            ValueKind::HttpsAddress,
            KeyDefault::Optional,
        ),
    ]
}

/// The keys of `storage` with bounds (CFG-5.6 to CFG-5.9, CFG-5.11 to CFG-5.13).
fn storage_bounded_keys() -> Vec<KeySpec> {
    use DurationUnit::{Days, Hours, Milliseconds, Minutes, Seconds};
    let duration = |key, least, most, default| {
        spec(
            storage(key),
            ValueKind::Duration { least, most },
            KeyDefault::Constant(Value::Duration(default)),
        )
    };
    let integer = |key, least, most, default| {
        spec(
            storage(key),
            ValueKind::Integer { least, most },
            KeyDefault::Constant(Value::Integer(default)),
        )
    };
    let of = Duration::whole;
    vec![
        duration(
            "fail_closed",
            of(5, Seconds),
            of(60, Seconds),
            of(10, Seconds),
        ),
        duration(
            "feed_round",
            of(500, Milliseconds),
            of(2, Seconds),
            of(2, Seconds),
        ),
        duration(
            "snapshot_every",
            of(1, Minutes),
            of(1, Hours),
            of(10, Minutes),
        ),
        integer("snapshot_records", 500, 100_000, 5_000),
        duration(
            "sign_of_life",
            of(10, Seconds),
            of(60, Seconds),
            of(30, Seconds),
        ),
        duration("removal_wait", of(1, Hours), of(30, Days), of(24, Hours)),
        duration("verify_every", of(1, Days), of(90, Days), of(30, Days)),
        integer("draft_snapshot_edits", 10, 1_000, 50),
    ]
}

/// The finding of rules 1 and 2 of CFG-1.8, at `/storage`, accepting `folder` and `endpoint`.
fn storage_finding() -> Finding {
    Finding::new(
        ConfigurationCode::ConfigInvalid,
        pointer(&[STORAGE]),
        vec!["folder".to_owned(), "endpoint".to_owned()],
    )
}

/// Rule 1 of CFG-1.8: the table `storage` is required.
fn storage_is_written(configuration: &Configuration) -> Vec<Finding> {
    if configuration.is_table_written(STORAGE) {
        Vec::new()
    } else {
        vec![storage_finding()]
    }
}

/// Rule 2 of CFG-1.8: with the table `storage`, exactly one of `folder` and `endpoint`.
fn one_kind_of_storage(configuration: &Configuration) -> Vec<Finding> {
    let folder = configuration.is_written(&storage("folder"));
    let endpoint = configuration.is_written(&storage("endpoint"));
    if configuration.is_table_written(STORAGE) && folder == endpoint {
        vec![storage_finding()]
    } else {
        Vec::new()
    }
}

/// Rule 3 of CFG-1.8: with `storage.endpoint` (and so, by rule 2, without a folder),
/// `storage.bucket` is required.
fn object_storage_has_a_bucket(configuration: &Configuration) -> Vec<Finding> {
    let bucket = storage("bucket");
    if uses_object_storage(configuration) && !configuration.is_written(&bucket) {
        vec![Finding::invalid(&bucket, Vec::new())]
    } else {
        Vec::new()
    }
}

/// Rule 4 of CFG-1.8: with `storage.folder` (and so, by rule 2, without an endpoint), one
/// finding at each key of object storage that is written.
fn folder_has_no_object_storage_key(configuration: &Configuration) -> Vec<Finding> {
    if !uses_folder(configuration) {
        return Vec::new();
    }
    OBJECT_STORAGE
        .into_iter()
        .map(storage)
        .filter(|key| configuration.is_written(key))
        .map(|key| Finding::invalid(&key, Vec::new()))
        .collect()
}

/// Whether the file writes `storage.folder` and not `storage.endpoint`.
fn uses_folder(configuration: &Configuration) -> bool {
    configuration.is_written(&storage("folder")) && !configuration.is_written(&storage("endpoint"))
}

/// Whether the file writes `storage.endpoint` and not `storage.folder`.
fn uses_object_storage(configuration: &Configuration) -> bool {
    configuration.is_written(&storage("endpoint")) && !configuration.is_written(&storage("folder"))
}

/// Completes the table `storage` (CFG-1.8): with a local folder, the keys of object storage
/// have no value; with object storage, `storage.token_service` left out takes
/// `https://sts.<region>.amazonaws.com` with the region in use (CFG-5.14).
fn complete_storage(configuration: &mut Configuration) {
    if uses_folder(configuration) {
        for key in OBJECT_STORAGE {
            configuration.remove(&storage(key));
        }
        return;
    }
    let token_service = storage("token_service");
    if uses_object_storage(configuration) && configuration.value(&token_service).is_none() {
        let region = configuration
            .text(&storage("region"))
            .unwrap_or(DEFAULT_REGION);
        let address = format!("https://sts.{region}.amazonaws.com");
        configuration.set(token_service, Value::Address(address));
    }
}
