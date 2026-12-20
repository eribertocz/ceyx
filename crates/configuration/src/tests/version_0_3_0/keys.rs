//! The keys of 0.3.0 that hold a duration or an integer, their defaults and their bounds
//! (CFG-5.15, CFG-6.1, CFG-6.2, CFG-6.7, CFG-6.8, CFG-6.10, CFG-7.1, CFG-7.7, CFG-7.10,
//! CFG-7.14), and the table `keys` of 0.3.0 (CFG-1.9).

use super::{changed, effective, file, one, read_0_3_0, value};
use crate::{KeyPath, Registry};

/// Checks the key `table.key`: its default in the effective configuration of the minimal
/// file, its two bounds accepted, and a value under and one over them refused at the key,
/// accepting the two bounds.
fn bounded(
    table: &'static str,
    key: &'static str,
    default: &str,
    bounds: [&str; 2],
    out: [&str; 2],
) {
    assert_eq!(
        effective(&[])[table][key],
        value(default),
        "the default of {table}.{key}"
    );
    let place = format!("/{table}/{key}");
    let accepted: Vec<&str> = bounds.iter().map(|bound| bound.trim_matches('"')).collect();
    for bound in bounds {
        let line = format!("{key} = {bound}");
        assert!(
            read_0_3_0(&file(&[(table, &line)])).is_ok(),
            "{table}.{key} = {bound}"
        );
    }
    for written in out {
        let line = format!("{key} = {written}");
        assert_eq!(
            changed(&[(table, &line)]),
            one(&place, &accepted),
            "{table}.{key} = {written}"
        );
    }
}

#[test]
fn cfg_1_9_the_registry_of_0_3_0_is_valid() {
    let registry = Registry::installation_0_3_0();
    assert!(Registry::new(registry.keys().to_vec(), Vec::new()).is_ok());
    for spec in registry.keys() {
        assert_eq!(
            KeyPath::parse(spec.path.as_str()).as_ref(),
            Some(&spec.path)
        );
    }
    assert_eq!(
        registry.keys().len(),
        Registry::installation_0_2_0().keys().len() + 12
    );
    assert_eq!(
        registry.required_tables(),
        ["accipiter", "identity", "keys", "server", "storage"]
    );
}

#[test]
fn cfg_1_9_cfg_3_23_test_case_9a_the_table_keys_requires_sessions_and_signing() {
    assert_eq!(
        changed(&[("keys", "-")]),
        one("/keys", &["sessions", "signing"])
    );
    assert_eq!(changed(&[("keys", "-signing")]), one("/keys/signing", &[]));
}

#[test]
fn cfg_5_15_storage_cleaning_every_is_from_1_hour_to_7_days() {
    bounded(
        "storage",
        "cleaning_every",
        "\"24h\"",
        ["\"1h\"", "\"7d\""],
        ["\"59m\"", "\"169h\""],
    );
}

#[test]
fn cfg_6_1_keep_activity_is_from_30_to_3650_days() {
    bounded(
        "keep",
        "activity",
        "\"400d\"",
        ["\"30d\"", "\"3650d\""],
        ["\"29d\"", "\"3651d\""],
    );
}

#[test]
fn cfg_6_2_keep_trash_is_from_1_to_365_days() {
    bounded(
        "keep",
        "trash",
        "\"30d\"",
        ["\"1d\"", "\"365d\""],
        ["\"23h\"", "\"366d\""],
    );
}

#[test]
fn cfg_6_7_keep_feeds_after_snapshot_is_from_1_hour_to_7_days() {
    bounded(
        "keep",
        "feeds_after_snapshot",
        "\"24h\"",
        ["\"1h\"", "\"7d\""],
        ["\"59m\"", "\"8d\""],
    );
}

#[test]
fn cfg_6_8_keep_browser_bundles_is_from_1_to_365_days() {
    bounded(
        "keep",
        "browser_bundles",
        "\"30d\"",
        ["\"1d\"", "\"365d\""],
        ["\"0d\"", "\"366d\""],
    );
}

#[test]
fn cfg_6_10_keep_unused_personal_folders_is_from_7_to_3650_days() {
    bounded(
        "keep",
        "unused_personal_folders",
        "\"90d\"",
        ["\"7d\"", "\"3650d\""],
        ["\"6d\"", "\"3651d\""],
    );
}

#[test]
fn cfg_7_1_limits_requests_per_minute_is_from_30_to_10000() {
    bounded(
        "limits",
        "requests_per_minute",
        "300",
        ["30", "10000"],
        ["29", "10001"],
    );
}

#[test]
fn cfg_7_7_limits_refused_acts_recorded_is_from_1_to_100() {
    bounded(
        "limits",
        "refused_acts_recorded",
        "10",
        ["1", "100"],
        ["0", "101"],
    );
}

#[test]
fn cfg_7_10_limits_imports_at_once_is_from_1_to_8() {
    bounded("limits", "imports_at_once", "2", ["1", "8"], ["0", "9"]);
}

#[test]
fn cfg_7_14_limits_folder_depth_is_from_2_to_16() {
    bounded("limits", "folder_depth", "8", ["2", "16"], ["1", "17"]);
}

#[test]
fn cfg_6_1_cfg_7_1_a_duration_is_a_string_and_an_integer_is_an_integer() {
    assert_eq!(
        changed(&[("keep", "activity = 400")]),
        one("/keep/activity", &["30d", "3650d"])
    );
    assert_eq!(
        changed(&[("limits", "requests_per_minute = \"300\"")]),
        one("/limits/requests_per_minute", &["30", "10000"])
    );
    assert_eq!(changed(&[("keep", "drafts = \"30d\"")]).len(), 1);
}
