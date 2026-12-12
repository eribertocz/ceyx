//! The registry of 0.1.0: the keys of CFG-2.9 and CFG-5 and the rules of CFG-1.8.

use crate::{Configuration, ConfigurationRefusal, KeyPath, Registry, effective_text, read};

/// An absolute path on this platform, ending in `name`.
pub(super) fn absolute_path(name: &str) -> String {
    if cfg!(windows) {
        format!("C:\\{name}")
    } else {
        format!("/{name}")
    }
}

/// The absolute path ending in `name`, as a TOML literal string.
pub(super) fn absolute(name: &str) -> String {
    format!("'{}'", absolute_path(name))
}

/// A file that uses the local folder `srv/ceyx`, with `extra` in its table `storage`.
pub(super) fn folder_file(extra: &str) -> String {
    format!("[storage]\nfolder = {}\n{extra}\n", absolute("srv/ceyx"))
}

/// A file that uses object storage, with `extra` in its table `storage`.
pub(super) fn object_storage_file(extra: &str) -> String {
    format!("[storage]\nendpoint = \"https://s3.example.test\"\nbucket = \"ceyx\"\n{extra}\n")
}

/// `text` read against the registry of the installation.
pub(super) fn installed(text: &str) -> Result<Configuration, ConfigurationRefusal> {
    read(text, &Registry::installation())
}

/// The findings of `text`, as (place, accepted), in their order; empty when it is valid.
pub(super) fn findings(text: &str) -> Vec<(String, Vec<String>)> {
    installed(text).map_or_else(
        |refusal| {
            refusal
                .findings()
                .iter()
                .map(|finding| {
                    assert_eq!(finding.code().as_str(), "CYX_ADM_CONFIG_INVALID");
                    (finding.place().to_owned(), finding.accepted().to_vec())
                })
                .collect()
        },
        |_| Vec::new(),
    )
}

/// The places of the findings of `text`.
fn places(text: &str) -> Vec<String> {
    findings(text).into_iter().map(|(place, _)| place).collect()
}

/// The key `text`.
fn key(text: &str) -> KeyPath {
    KeyPath::parse(text).unwrap()
}

/// The finding of rules 1 and 2 of CFG-1.8.
fn storage_finding() -> Vec<(String, Vec<String>)> {
    vec![(
        "/storage".to_owned(),
        vec!["folder".to_owned(), "endpoint".to_owned()],
    )]
}

#[test]
fn cfg_1_8_test_case_11_one_finding_for_each_rule_broken() {
    assert_eq!(
        findings("[observability]\nlogs = \"stdout\"\n"),
        storage_finding()
    );
    let both = folder_file("endpoint = \"https://s3.example.test\"\nbucket = \"ceyx\"");
    assert_eq!(findings(&both), storage_finding());
    assert_eq!(
        places("[storage]\nendpoint = \"https://s3.example.test\"\n"),
        ["/storage/bucket"]
    );
    assert_eq!(
        places(&folder_file("region = \"eu-west-1\"")),
        ["/storage/region"]
    );
}

#[test]
fn cfg_1_8_test_case_4_an_empty_file_is_one_finding_at_storage() {
    assert_eq!(findings(""), storage_finding());
    assert_eq!(findings("[storage]\n"), storage_finding());
    assert_eq!(
        findings("[storage]\nregion = \"eu-west-1\"\n"),
        storage_finding()
    );
}

#[test]
fn cfg_1_8_test_case_5_each_key_of_object_storage_with_a_folder_is_a_finding() {
    let text = folder_file("region = \"eu-west-1\"\nbucket = \"ceyx\"\ncredentials = \"instance\"");
    assert_eq!(
        places(&text),
        ["/storage/bucket", "/storage/credentials", "/storage/region"]
    );
    let every = folder_file(
        "endpoint = \"https://s3.example.test\"\nbucket = \"b\"\nprefix = \"p\"\nregion = \"r\"\naddressing = \"path\"\ncredentials = \"instance\"\ntoken_service = \"https://sts.example.test\"",
    );
    assert_eq!(findings(&every), storage_finding());
    let without_endpoint = folder_file(
        "bucket = \"b\"\nprefix = \"\"\nregion = \"r\"\naddressing = \"path\"\ncredentials = \"instance\"\ntoken_service = \"https://sts.example.test\"",
    );
    assert_eq!(
        places(&without_endpoint),
        [
            "/storage/addressing",
            "/storage/bucket",
            "/storage/credentials",
            "/storage/prefix",
            "/storage/region",
            "/storage/token_service",
        ]
    );
}

#[test]
fn cfg_1_8_rules_wait_for_every_single_key_to_be_valid() {
    assert_eq!(
        places("[storage]\nendpoint = \"ftp://s3.example.test\"\n"),
        ["/storage/endpoint"]
    );
    assert_eq!(
        places("[storage]\nfail_closed = \"1s\"\n"),
        ["/storage/fail_closed"]
    );
}

#[test]
fn cfg_5_1_cfg_5_10_cfg_2_9_test_case_2_a_folder_alone_gives_every_default() {
    let configuration = installed(&folder_file("")).unwrap();
    let folder = toml::Value::String(absolute_path("srv/ceyx"));
    let expected = format!(
        "[observability]\n\
        logs = \"stdout\"\n\
        \n\
        [storage]\n\
        cleaning = \"server\"\n\
        draft_snapshot_edits = 50\n\
        fail_closed = \"10s\"\n\
        feed_round = \"2s\"\n\
        folder = {folder}\n\
        removal_wait = \"24h\"\n\
        sign_of_life = \"30s\"\n\
        snapshot_every = \"10m\"\n\
        snapshot_records = 5000\n\
        verify_every = \"30d\"\n"
    );
    assert_eq!(effective_text(&configuration), expected);
    assert_eq!(configuration.value(&key("storage.token_service")), None);
    assert_eq!(configuration.value(&key("observability.traces")), None);
    assert_eq!(configuration.value(&key("observability.metrics")), None);
}

#[test]
fn cfg_1_8_cfg_5_2_cfg_5_3_cfg_5_5_cfg_5_14_test_case_3_the_token_service_follows_the_region() {
    let configuration = installed(&object_storage_file("")).unwrap();
    assert_eq!(
        configuration.address(&key("storage.token_service")),
        Some("https://sts.us-east-1.amazonaws.com")
    );
    let text = effective_text(&configuration);
    assert!(text.contains("token_service = \"https://sts.us-east-1.amazonaws.com\"\n"));
    assert!(text.contains("region = \"us-east-1\"\n"));
    assert!(text.contains("prefix = \"\"\n"));
    assert!(text.contains("addressing = \"path\"\n"));
    assert!(text.contains("credentials = \"environment\"\n"));
    let configuration = installed(&object_storage_file("region = \"eu-west-1\"")).unwrap();
    assert_eq!(
        configuration.address(&key("storage.token_service")),
        Some("https://sts.eu-west-1.amazonaws.com")
    );
    let written = object_storage_file("token_service = \"https://sts.example.test/\"");
    assert_eq!(
        installed(&written)
            .unwrap()
            .address(&key("storage.token_service")),
        Some("https://sts.example.test/")
    );
}

#[test]
fn cfg_1_3_no_key_of_the_installation_is_required_by_its_table() {
    let text = format!("{}[observability]\nlogs = \"stdout\"\n", folder_file(""));
    assert_eq!(findings(&text), Vec::new());
    assert_eq!(findings(&object_storage_file("")), Vec::new());
}

/// The bounds of the keys of CFG-5 with a range: key, least, one under, most, one over.
const BOUNDS: [(&str, &str, &str, &str, &str); 8] = [
    ("fail_closed", "\"5s\"", "\"4s\"", "\"60s\"", "\"61s\""),
    (
        "feed_round",
        "\"500ms\"",
        "\"499ms\"",
        "\"2s\"",
        "\"2001ms\"",
    ),
    ("snapshot_every", "\"1m\"", "\"59s\"", "\"1h\"", "\"61m\""),
    ("snapshot_records", "500", "499", "100000", "100001"),
    ("sign_of_life", "\"10s\"", "\"9s\"", "\"60s\"", "\"61s\""),
    ("removal_wait", "\"1h\"", "\"59m\"", "\"30d\"", "\"721h\""),
    ("verify_every", "\"1d\"", "\"23h\"", "\"90d\"", "\"91d\""),
    ("draft_snapshot_edits", "10", "9", "1000", "1001"),
];

#[test]
fn cfg_5_6_cfg_5_7_cfg_5_8_cfg_5_9_cfg_5_11_cfg_5_12_cfg_5_13_test_case_6_each_bound() {
    for (name, least, under, most, over) in BOUNDS {
        for accepted in [least, most] {
            let text = folder_file(&format!("{name} = {accepted}"));
            assert_eq!(findings(&text), Vec::new(), "{name} {accepted}");
        }
        let unquote = |text: &str| text.trim_matches('"').to_owned();
        let bound_texts = [least, most].map(unquote);
        for refused in [under, over] {
            let text = folder_file(&format!("{name} = {refused}"));
            let found = findings(&text);
            assert_eq!(found.len(), 1, "{name} {refused}");
            assert_eq!(found[0].0, format!("/storage/{name}"));
            assert_eq!(found[0].1, bound_texts, "{name} {refused}");
        }
    }
}

#[test]
fn cfg_5_4_cfg_5_10_the_choices_of_storage() {
    for (name, words) in [
        ("addressing", ["path", "virtual_host"]),
        ("cleaning", ["server", "command"]),
    ] {
        let file = |written: &str| {
            if name == "addressing" {
                object_storage_file(&format!("{name} = \"{written}\""))
            } else {
                folder_file(&format!("{name} = \"{written}\""))
            }
        };
        for word in words {
            assert_eq!(findings(&file(word)), Vec::new(), "{name} {word}");
        }
        let expected = vec![(
            format!("/storage/{name}"),
            words.map(str::to_owned).to_vec(),
        )];
        assert_eq!(findings(&file("other")), expected, "{name}");
    }
}

#[test]
fn cfg_2_9_traces_and_metrics_have_no_default_and_are_not_required() {
    let text = format!(
        "{}[observability]\ntraces = \"https://collector.example.test\"\n",
        folder_file("")
    );
    let configuration = installed(&text).unwrap();
    assert!(
        configuration
            .destination(&key("observability.traces"))
            .is_some()
    );
    assert_eq!(configuration.value(&key("observability.metrics")), None);
    assert!(effective_text(&configuration).contains("logs = \"stdout\"\n"));
}

#[test]
fn cfg_1_2_a_key_of_a_later_version_is_refused() {
    for later in [
        "[server]\naddress = \"https://ceyx.example.test\"\n",
        "[session]\nidle = \"2h\"\n",
    ] {
        let text = format!("{}{later}", folder_file(""));
        assert_eq!(findings(&text).len(), 1, "{later}");
    }
}
