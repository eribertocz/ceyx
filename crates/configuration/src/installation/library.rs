//! The keys of 0.3.0: the shareable groups (CFG-3.8, ROL-1.5), the keys that sign (CFG-3.23),
//! the cleaning of storage (CFG-5.15), the keeping times of the library (CFG-6.1, CFG-6.2,
//! CFG-6.7, CFG-6.8, CFG-6.10) and its limits of use (CFG-7.1, CFG-7.7, CFG-7.10, CFG-7.14).

use super::{
    complete_storage, cross_rules_with, keys_of_0_2_0, missing_tables, people,
    required_tables_of_0_2_0, server, sorted, spec, tables_requiring,
};
use crate::configuration::Configuration;
use crate::duration::{Duration, DurationUnit};
use crate::finding::Finding;
use crate::key::KeyPath;
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::registry::Registry;

/// The keys `keys` requires when it is written in 0.3.0, in byte order (CFG-1.9, rule 1).
pub(super) const KEYS_REQUIRED: [&str; 2] = ["sessions", "signing"];
/// The most shareable groups (CFG-3.8).
const MOST_SHAREABLE_GROUPS: u32 = 10_000;
/// The most keys of `keys.signing` (CFG-3.23).
const MOST_SIGNING_KEYS: u32 = 4;

impl Registry {
    /// The registry of 0.3.0: that of 0.2.0 with the keys of CFG-3.8, CFG-3.23, CFG-5.15,
    /// CFG-6.1, CFG-6.2, CFG-6.7, CFG-6.8, CFG-6.10, CFG-7.1, CFG-7.7, CFG-7.10 and CFG-7.14,
    /// with its rules and required tables; the table `keys` requires `sessions` and
    /// `signing`. Whether two shareable groups have one name compared as CNV-4.2 says is
    /// checked through Text, not here.
    ///
    /// ```
    /// use ceyx_configuration::Registry;
    ///
    /// let has_groups = |registry: Registry| {
    ///     registry.keys().iter().any(|key| key.path.as_str() == "roles.shareable_groups")
    /// };
    /// assert!(has_groups(Registry::installation_0_3_0()));
    /// assert!(!has_groups(Registry::installation_0_2_0()));
    /// ```
    #[must_use]
    pub fn installation_0_3_0() -> Self {
        Self::of_version(
            sorted(keys_of_0_3_0()),
            cross_rules_with(
                tables_of_0_3_0_are_written,
                people::one_client_proof,
                server::development_is_local,
            ),
            vec![complete_storage],
            required_tables_of_0_2_0(),
        )
    }
}

/// The keys of 0.3.0, in no order.
pub(super) fn keys_of_0_3_0() -> Vec<KeySpec> {
    [keys_of_0_2_0(), library_keys(), bounded_keys()].concat()
}

/// Rule 1 of CFG-1.9 in 0.3.0: the table `keys` requires `sessions` and `signing`.
fn tables_of_0_3_0_are_written(configuration: &Configuration) -> Vec<Finding> {
    missing_tables(configuration, &tables_requiring(&KEYS_REQUIRED))
}

/// `roles.shareable_groups` (CFG-3.8), left out empty, and `keys.signing` (CFG-3.23), 1 to 4
/// secrets, required.
fn library_keys() -> Vec<KeySpec> {
    vec![
        spec(
            KeyPath::known("roles", "shareable_groups"),
            ValueKind::List {
                item: Box::new(ValueKind::ShareableGroup),
                least: 0,
                most: MOST_SHAREABLE_GROUPS,
            },
            KeyDefault::Constant(Value::List(Vec::new())),
        ),
        spec(
            KeyPath::known("keys", "signing"),
            ValueKind::List {
                item: Box::new(ValueKind::Secret),
                least: 1,
                most: MOST_SIGNING_KEYS,
            },
            KeyDefault::Required,
        ),
    ]
}

/// The keys of 0.3.0 that hold a duration (CFG-5.15, CFG-6.1, CFG-6.2, CFG-6.7, CFG-6.8,
/// CFG-6.10) or an integer (CFG-7.1, CFG-7.7, CFG-7.10, CFG-7.14), with their bounds and
/// defaults.
fn bounded_keys() -> Vec<KeySpec> {
    let integer = |key, (least, most), default| {
        spec(
            KeyPath::known("limits", key),
            ValueKind::Integer { least, most },
            KeyDefault::Constant(Value::Integer(default)),
        )
    };
    let mut keys = duration_keys();
    keys.extend([
        integer("requests_per_minute", (30, 10_000), 300),
        integer("refused_acts_recorded", (1, 100), 10),
        integer("imports_at_once", (1, 8), 2),
        integer("folder_depth", (2, 16), 8),
    ]);
    keys
}

/// The keys of 0.3.0 that hold a duration, with their bounds and defaults (CFG-5.15, CFG-6.1,
/// CFG-6.2, CFG-6.7, CFG-6.8, CFG-6.10).
fn duration_keys() -> Vec<KeySpec> {
    use DurationUnit::{Days, Hours};
    let of = Duration::whole;
    let duration = |table, key, (least, most), default| {
        spec(
            KeyPath::known(table, key),
            ValueKind::Duration { least, most },
            KeyDefault::Constant(Value::Duration(default)),
        )
    };
    let keep = |key, bounds, default| duration("keep", key, bounds, default);
    vec![
        duration(
            "storage",
            "cleaning_every",
            (of(1, Hours), of(7, Days)),
            of(24, Hours),
        ),
        keep("activity", (of(30, Days), of(3_650, Days)), of(400, Days)),
        keep("trash", (of(1, Days), of(365, Days)), of(30, Days)),
        keep(
            "feeds_after_snapshot",
            (of(1, Hours), of(7, Days)),
            of(24, Hours),
        ),
        keep(
            "browser_bundles",
            (of(1, Days), of(365, Days)),
            of(30, Days),
        ),
        keep(
            "unused_personal_folders",
            (of(7, Days), of(3_650, Days)),
            of(90, Days),
        ),
    ]
}
