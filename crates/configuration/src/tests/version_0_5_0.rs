//! The keys of 0.5.0: the most work a server holds at once and when it refuses it (CFG-2.5 to
//! CFG-2.8), the brake of SGN-5.7 (CFG-3.18) and the recent dashboards (CFG-7.15).

use super::version_0_4_0::file;
use crate::{Configuration, ConfigurationRefusal, KeyPath, Registry, read, schema_text};

/// `line` of `table` added to the minimal file, read against the registry of 0.5.0.
fn read_with(table: &'static str, line: &str) -> Result<Configuration, ConfigurationRefusal> {
    read(&file(&[(table, line)]), &Registry::installation_0_5_0())
}

/// The findings of `line` of `table`, as (place, accepted); each is `CYX_ADM_CONFIG_INVALID`.
fn findings(table: &'static str, line: &str) -> Vec<(String, Vec<String>)> {
    read_with(table, line).map_or_else(
        |refusal| {
            let findings = refusal.findings().iter();
            let told = findings.map(|finding| {
                assert_eq!(finding.code().as_str(), "CYX_ADM_CONFIG_INVALID");
                (finding.place().to_owned(), finding.accepted().to_vec())
            });
            told.collect()
        },
        |_| Vec::new(),
    )
}

/// One finding at `place`, accepting `accepted`.
fn one(place: &str, accepted: &[&str]) -> (String, Vec<String>) {
    let accepted = accepted.iter().map(|text| (*text).to_owned()).collect();
    (place.to_owned(), accepted)
}

/// The key `text` of `configuration`, an integer.
fn integer(configuration: &Configuration, text: &str) -> Option<i64> {
    configuration.integer(&KeyPath::parse(text).unwrap())
}

/// Checks that `key` of `table` is an integer of `least` to `most`, `default` when it is left out.
fn assert_integer(table: &'static str, key: &str, (least, most): (i64, i64), default: i64) {
    let path = format!("{table}.{key}");
    let left_out = read_with("server", "drain = \"30s\"").unwrap();
    assert_eq!(integer(&left_out, &path), Some(default));
    for accepted in [least, most] {
        let written = read_with(table, &format!("{key} = {accepted}")).unwrap();
        assert_eq!(integer(&written, &path), Some(accepted));
    }
    let bounds = [least.to_string(), most.to_string()];
    let bounds = [bounds[0].as_str(), bounds[1].as_str()];
    for refused in [least - 1, most + 1] {
        assert_eq!(
            findings(table, &format!("{key} = {refused}")),
            [one(&format!("/{table}/{key}"), &bounds)]
        );
    }
}

#[test]
fn cfg_2_5_the_requests_in_progress_are_2000_from_100_to_100000() {
    assert_integer("server", "requests_in_progress", (100, 100_000), 2_000);
}

#[test]
fn cfg_2_6_the_event_streams_are_10000_from_100_to_100000() {
    assert_integer("server", "event_streams", (100, 100_000), 10_000);
}

#[test]
fn cfg_3_18_the_brake_of_invalid_tokens_is_10_from_3_to_100() {
    assert_integer("accipiter", "invalid_token_brake", (3, 100), 10);
}

#[test]
fn cfg_7_3_the_panel_calls_at_once_are_2_from_1_to_8() {
    assert_integer("limits", "panel_calls", (1, 8), 2);
}

#[test]
fn cfg_7_15_the_recent_dashboards_are_50_from_10_to_200() {
    assert_integer("limits", "recent_dashboards", (10, 200), 50);
}

#[test]
fn cfg_2_7_an_overloaded_server_asks_to_wait_1_second_up_to_60() {
    let path = KeyPath::parse("server.overload_retry_after").unwrap();
    let wait = |line| {
        let read = read_with("server", line).unwrap();
        read.duration(&path).unwrap().as_text().to_owned()
    };
    assert_eq!(wait("drain = \"30s\""), "1s");
    assert_eq!(wait("overload_retry_after = \"60s\""), "60s");
    for refused in ["\"500ms\"", "\"61s\"", "1"] {
        assert_eq!(
            findings("server", &format!("overload_retry_after = {refused}")),
            [one("/server/overload_retry_after", &["1s", "60s"])]
        );
    }
}

/// The findings of `server.shed_thresholds` written as `list`, each place without that of the key.
fn of_shares(list: &str) -> Vec<(String, Vec<String>)> {
    let place = "/server/shed_thresholds";
    findings("server", &format!("shed_thresholds = {list}"))
        .into_iter()
        .map(|(at, accepted)| (at.strip_prefix(place).unwrap().to_owned(), accepted))
        .collect()
}

#[test]
fn cfg_2_8_the_shares_are_six_that_rise_to_100() {
    let effective = |line| crate::effective_text(&read_with("server", line).unwrap());
    let written = "shed_thresholds = [70, 75, 80, 85, 90, 100]\n";
    assert!(effective("drain = \"30s\"").contains(written));
    assert_eq!(of_shares("[50, 51, 52, 53, 54, 100]"), []);
    for list in [
        "[]",
        "[100]",
        "[70, 75, 80, 90, 100]",
        "[70, 75, 80, 85, 90, 95, 100]",
    ] {
        assert_eq!(of_shares(list), [one("", &["6"])], "{list}");
    }
    let bounds = ["50", "100"];
    assert_eq!(
        of_shares("[49, 75, 80, 85, \"90\", 101]"),
        [one("/0", &bounds), one("/4", &bounds), one("/5", &bounds)]
    );
}

#[test]
fn cfg_2_8_a_share_not_greater_than_the_one_before_and_a_last_one_under_100_are_told() {
    assert_eq!(
        of_shares("[70, 70, 80, 60, 90, 100]"),
        [one("/1", &[]), one("/3", &[])]
    );
    assert_eq!(of_shares("[70, 75, 80, 85, 100, 100]"), [one("/5", &[])]);
    for last in ["99", "90"] {
        let list = format!("[70, 75, 80, 85, 90, {last}]");
        assert_eq!(of_shares(&list), [one("/5", &["100"])]);
    }
}

#[test]
fn cfg_4_3_the_version_of_accipiter_has_the_form_of_a_version() {
    assert_eq!(findings("accipiter", "version = \"0.9.0\""), []);
    for refused in ["\"0.9\"", "\"v0.9.0\"", "\"0.09.0\"", "9"] {
        assert_eq!(
            findings("accipiter", &format!("version = {refused}")),
            [one("/accipiter/version", &[])]
        );
    }
}

#[test]
fn sgn_12_6_test_case_7_the_resource_of_accipiter_has_up_to_2048_characters() {
    let start = "https://accipiter.example.com/";
    for (characters, refused) in [(73, false), (2_048, false), (2_049, true)] {
        let resource = format!("{start}{}", "a".repeat(characters - start.len()));
        let line = format!("resource = \"{resource}\"");
        if refused {
            let expected = one("/accipiter/resource", &["1", "2048"]);
            assert_eq!(findings("accipiter", &line), [expected]);
        } else {
            let read = read_with("accipiter", &line).unwrap();
            let path = KeyPath::parse("accipiter.resource").unwrap();
            assert_eq!(read.text(&path), Some(resource.as_str()));
        }
    }
    assert_eq!(findings("accipiter", "resource = \"\"").len(), 1);
}

#[test]
fn cfg_1_2_the_registry_of_0_5_0_is_valid_and_adds_only_its_keys() {
    let registry = Registry::installation_0_5_0();
    assert!(Registry::new(registry.keys().to_vec(), Vec::new()).is_ok());
    let before = Registry::installation_0_4_0();
    let entered: Vec<&str> = registry
        .keys()
        .iter()
        .filter(|spec| !before.keys().contains(spec))
        .map(|spec| spec.path.as_str())
        .collect();
    assert_eq!(
        entered,
        [
            "accipiter.invalid_token_brake",
            "limits.panel_calls",
            "limits.recent_dashboards",
            "server.event_streams",
            "server.overload_retry_after",
            "server.requests_in_progress",
            "server.shed_thresholds",
        ]
    );
    let schema = schema_text(&registry);
    for expected in [
        "\"requests_in_progress\":{\"default\":2000,\"maximum\":100000,\"minimum\":100,\
         \"type\":\"integer\"}",
        "\"shed_thresholds\":{\"default\":[70,75,80,85,90,100],\"items\":{\"maximum\":100,\
         \"minimum\":50,\"type\":\"integer\"},\"maxItems\":6,\"type\":\"array\"}",
    ] {
        assert!(schema.contains(expected), "{schema}");
    }
}
