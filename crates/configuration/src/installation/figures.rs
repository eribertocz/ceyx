//! The registry of 0.5.0: the most work a server holds at once and when it refuses it (CFG-2.5 to
//! CFG-2.8), the brake of the tokens Accipiter refuses (CFG-3.18), and the panel calls at once and the
//! recent dashboards of a person (CFG-7.3, CFG-7.15).

use super::content::ACCIPITER;
use super::server::SERVER;
use super::{sorted, spec};
use crate::configuration::Configuration;
use crate::duration::{Duration, DurationUnit};
use crate::finding::{ConfigurationCode, Finding};
use crate::key::KeyPath;
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::registry::Registry;

/// The key of the shares of `server.requests_in_progress` from which each class of work is refused
/// (CFG-2.8).
const SHED_THRESHOLDS: &str = "shed_thresholds";
/// The classes of work that are refused, one share each (PRF-6.5).
const CLASSES: u32 = 6;
/// The shares when the file leaves them out, in the order of PRF-6.5.
const DEFAULT_SHARES: [i64; 6] = [70, 75, 80, 85, 90, 100];
/// The least share.
const LEAST_SHARE: i64 = 50;
/// The greatest share, which is always the last.
const WHOLE: i64 = 100;

impl Registry {
    /// The registry of 0.5.0: that of 0.4.0 with the keys of CFG-2.5 to CFG-2.8, CFG-3.18,
    /// CFG-7.3 and CFG-7.15 and, after its rules, the one over the items of `server.shed_thresholds`.
    ///
    /// ```
    /// use ceyx_configuration::Registry;
    ///
    /// let has_brake = |registry: Registry| {
    ///     registry.keys().iter().any(|key| key.path.as_str() == "accipiter.invalid_token_brake")
    /// };
    /// assert!(has_brake(Registry::installation_0_5_0()));
    /// assert!(!has_brake(Registry::installation_0_4_0()));
    /// ```
    #[must_use]
    pub fn installation_0_5_0() -> Self {
        let mut registry = Self::installation_0_4_0();
        let keys = [registry.keys().to_vec(), overload_keys(), other_keys()].concat();
        registry.enter(sorted(keys), shares_rise_to_the_whole);
        registry
    }
}

/// The key `key` of `table`: an integer of `bounds` that is `default` when it is left out.
fn integer(
    table: &'static str,
    key: &'static str,
    (least, most): (i64, i64),
    default: i64,
) -> KeySpec {
    spec(
        KeyPath::known(table, key),
        ValueKind::Integer { least, most },
        KeyDefault::Constant(Value::Integer(default)),
    )
}

/// The keys of `server` that bound its work (CFG-2.5 to CFG-2.8). That the shares are six is said
/// by [`shares_rise_to_the_whole`], whose finding gives how many.
fn overload_keys() -> Vec<KeySpec> {
    let seconds = |count| Duration::whole(count, DurationUnit::Seconds);
    vec![
        integer(SERVER, "requests_in_progress", (100, 100_000), 2_000),
        integer(SERVER, "event_streams", (100, 100_000), 10_000),
        spec(
            KeyPath::known(SERVER, "overload_retry_after"),
            ValueKind::Duration {
                least: seconds(1),
                most: seconds(60),
            },
            KeyDefault::Constant(Value::Duration(seconds(1))),
        ),
        spec(
            KeyPath::known(SERVER, SHED_THRESHOLDS),
            ValueKind::List {
                item: Box::new(ValueKind::Integer {
                    least: LEAST_SHARE,
                    most: WHOLE,
                }),
                least: 0,
                most: CLASSES,
            },
            KeyDefault::Constant(Value::List(DEFAULT_SHARES.map(Value::Integer).to_vec())),
        ),
    ]
}

/// The brake of SGN-5.7 (CFG-3.18), the panel calls at once of ADM-5.1 (CFG-7.3) and the recent
/// dashboards of CON-19.5 (CFG-7.15).
fn other_keys() -> Vec<KeySpec> {
    vec![
        integer(ACCIPITER, "invalid_token_brake", (3, 100), 10),
        integer("limits", "panel_calls", (1, 8), 2),
        integer("limits", "recent_dashboards", (10, 200), 50),
    ]
}

/// The bounds of CFG-2.8 over the items of `server.shed_thresholds`: they are six, else a finding at
/// the key; the last is 100, else a finding at it that accepts `100`; and each is greater than the
/// one before, else a finding at it that accepts nothing.
fn shares_rise_to_the_whole(configuration: &Configuration) -> Vec<Finding> {
    let path = KeyPath::known(SERVER, SHED_THRESHOLDS);
    let Some(Value::List(shares)) = configuration.value(&path) else {
        return Vec::new();
    };
    if shares.len() != DEFAULT_SHARES.len() {
        return vec![Finding::invalid(&path, vec![CLASSES.to_string()])];
    }
    let shares: Vec<i64> = shares.iter().filter_map(share).collect();
    let last = shares.len().saturating_sub(1);
    let mut findings = Vec::new();
    for (index, share) in shares.iter().enumerate() {
        let before = index.checked_sub(1).and_then(|before| shares.get(before));
        if index == last && *share != WHOLE {
            findings.push(at_share(index, vec![WHOLE.to_string()]));
        } else if before.is_some_and(|before| before >= share) {
            findings.push(at_share(index, Vec::new()));
        }
    }
    findings
}

/// The share of an item of the list.
const fn share(item: &Value) -> Option<i64> {
    match item {
        Value::Integer(share) => Some(*share),
        _ => None,
    }
}

/// The finding at the item `index` of `server.shed_thresholds`, accepting `accepted`.
fn at_share(index: usize, accepted: Vec<String>) -> Finding {
    Finding::new(
        ConfigurationCode::ConfigInvalid,
        crate::key::pointer(&[SERVER, SHED_THRESHOLDS, &index.to_string()]),
        accepted,
    )
}
