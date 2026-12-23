//! The keys of the table `storage` (CFG-5) and the rules over several of them (CFG-1.8).

use super::spec;
use crate::configuration::Configuration;
use crate::duration::{Duration, DurationUnit};
use crate::finding::{ConfigurationCode, Finding};
use crate::forms::Credentials;
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};

/// The table of storage (CFG-5).
pub(super) const STORAGE: &str = "storage";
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

/// The key `key` of `storage`.
fn storage(key: &'static str) -> KeyPath {
    KeyPath::known(STORAGE, key)
}

/// The keys of `storage` that choose and reach the storage (CFG-5.1 to CFG-5.5, CFG-5.10,
/// CFG-5.14).
pub(super) fn storage_keys() -> Vec<KeySpec> {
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
pub(super) fn storage_bounded_keys() -> Vec<KeySpec> {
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
pub(super) fn storage_is_written(configuration: &Configuration) -> Vec<Finding> {
    if configuration.is_table_written(STORAGE) {
        Vec::new()
    } else {
        vec![storage_finding()]
    }
}

/// Rule 2 of CFG-1.8: with the table `storage`, exactly one of `folder` and `endpoint`.
pub(super) fn one_kind_of_storage(configuration: &Configuration) -> Vec<Finding> {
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
pub(super) fn object_storage_has_a_bucket(configuration: &Configuration) -> Vec<Finding> {
    let bucket = storage("bucket");
    if uses_object_storage(configuration) && !configuration.is_written(&bucket) {
        vec![Finding::invalid(&bucket, Vec::new())]
    } else {
        Vec::new()
    }
}

/// Rule 4 of CFG-1.8: with `storage.folder` (and so, by rule 2, without an endpoint), one
/// finding at each key of object storage that is written.
pub(super) fn folder_has_no_object_storage_key(configuration: &Configuration) -> Vec<Finding> {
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
pub(super) fn complete_storage(configuration: &mut Configuration) {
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
