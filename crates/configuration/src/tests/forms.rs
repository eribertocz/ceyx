//! The forms of values of 0.1.0, on the registry of the installation (CFG-1.7).

use super::installation::{
    absolute, absolute_path, findings, folder_file, installed, object_storage_file,
};
use crate::{Credentials, Destination, KeyPath, effective_text};

/// The findings of `extra` written after an object storage table, as (place, accepted).
fn object_storage_findings(extra: &str) -> Vec<(String, Vec<String>)> {
    findings(&object_storage_file(extra))
}

/// The findings of `observability` written as the table `observability` of a file that uses a
/// local folder.
fn observability_findings(observability: &str) -> Vec<(String, Vec<String>)> {
    findings(&format!(
        "{}[observability]\n{observability}\n",
        folder_file("")
    ))
}

/// The one finding expected at `place`, accepting `accepted`.
fn one(place: &str, accepted: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(
        place.to_owned(),
        accepted.iter().map(|text| (*text).to_owned()).collect(),
    )]
}

#[test]
fn cfg_1_7_test_case_10_each_key_is_refused_naming_what_is_accepted() {
    assert_eq!(
        object_storage_findings("region = \"EU West\""),
        one("/storage/region", &["1", "63"])
    );
    assert_eq!(
        object_storage_findings("prefix = \"a//b\""),
        one("/storage/prefix", &["0", "256"])
    );
    assert_eq!(
        object_storage_findings("credentials = { file = \"relative\" }"),
        one("/storage/credentials/file", &[])
    );
}

#[test]
fn cfg_1_7_test_case_12_an_http_or_stdout_destination_of_traces_and_metrics_is_refused() {
    assert_eq!(
        observability_findings("traces = \"http://collector:4318\""),
        one("/observability/traces", &["https"])
    );
    assert_eq!(
        observability_findings("metrics = \"stdout\""),
        one("/observability/metrics", &["https"])
    );
    assert_eq!(
        observability_findings("logs = \"http://collector:4318\""),
        one("/observability/logs", &["stdout", "https"])
    );
}

#[test]
fn cfg_1_7_test_case_8_logs_may_go_to_an_otlp_address_with_a_path() {
    let written = "https://collector.example.test/otlp/";
    let configuration = installed(&observability_text(&format!("logs = \"{written}\""))).unwrap();
    assert_eq!(
        configuration.destination(&path("observability.logs")),
        Some(&Destination::Otlp(written.to_owned()))
    );
    for destination in [
        "https://collector.example.test",
        "https://collector.example.test:4318/",
        "https://collector.example.test/a/b%20c",
    ] {
        for key in ["logs", "traces", "metrics"] {
            assert_eq!(
                observability_findings(&format!("{key} = \"{destination}\"")),
                Vec::new(),
                "{key} {destination}"
            );
        }
    }
    for refused in [
        "https://user@collector.example.test",
        "https://collector.example.test?q=1",
        "https://collector.example.test/#f",
        "https://",
        "stdout ",
        "collector.example.test",
    ] {
        assert_eq!(
            observability_findings(&format!("traces = \"{refused}\"")),
            one("/observability/traces", &["https"]),
            "{refused}"
        );
    }
}

#[test]
fn cfg_1_7_test_case_7_credentials_are_a_word_or_a_file_table() {
    for (written, expected) in [
        ("\"instance\"", Credentials::Instance),
        ("\"environment\"", Credentials::Environment),
        ("\"web_identity\"", Credentials::WebIdentity),
    ] {
        let configuration =
            installed(&object_storage_file(&format!("credentials = {written}"))).unwrap();
        assert_eq!(
            configuration.credentials(&path("storage.credentials")),
            Some(&expected)
        );
    }
    let file = absolute("k");
    let configuration = installed(&object_storage_file(&format!(
        "credentials = {{ file = {file} }}"
    )))
    .unwrap();
    assert!(matches!(
        configuration.credentials(&path("storage.credentials")),
        Some(Credentials::File(_))
    ));
    assert!(effective_text(&configuration).contains("credentials = { file = "));
    assert_eq!(
        object_storage_findings(&format!("credentials = {{ file = {file}, other = 1 }}")),
        one("/storage/credentials/other", &[])
    );
    let four = ["environment", "web_identity", "instance", "file"];
    for refused in ["\"keys\"", "{}", "1", "{ file = 1 }"] {
        let expected = if refused == "{ file = 1 }" {
            one("/storage/credentials/file", &[])
        } else {
            one("/storage/credentials", &four)
        };
        assert_eq!(
            object_storage_findings(&format!("credentials = {refused}")),
            expected,
            "{refused}"
        );
    }
}

#[test]
fn cfg_1_7_a_path_is_absolute_and_of_1_to_4096_bytes() {
    let root = absolute_path("");
    let fitting = format!("{root}{}", "a".repeat(4096 - root.len()));
    assert_eq!(findings(&folder_text(&format!("'{fitting}'"))), Vec::new());
    let too_long = format!("'{fitting}a'");
    for refused in [too_long.as_str(), "\"relative/ceyx\"", "\"\"", "1"] {
        assert_eq!(
            findings(&folder_text(refused)),
            one("/storage/folder", &[]),
            "{refused}"
        );
    }
}

#[test]
fn cfg_1_7_an_address_is_http_or_https_with_a_host_and_no_path() {
    for accepted in [
        "http://s3.example.test",
        "https://s3.example.test:9000",
        "https://s3.example.test/",
        "http://[::1]:9000",
        "http://192.0.2.1",
    ] {
        let text = format!("[storage]\nendpoint = \"{accepted}\"\nbucket = \"ceyx\"\n");
        assert_eq!(findings(&text), Vec::new(), "{accepted}");
    }
    for refused in [
        "ftp://s3.example.test",
        "HTTPS://s3.example.test",
        "https://",
        "https://:9000",
        "https://user@s3.example.test",
        "https://s3.example.test/bucket",
        "https://s3.example.test?q",
        "https://s3.example.test#f",
        "https://s3.example.test:99999",
        "https://s3.example.test:",
        "https://s3 example.test",
        "s3.example.test",
    ] {
        let text = format!("[storage]\nendpoint = \"{refused}\"\nbucket = \"ceyx\"\n");
        assert_eq!(
            findings(&text),
            one("/storage/endpoint", &["http", "https"]),
            "{refused}"
        );
    }
}

#[test]
fn cfg_1_7_an_https_address_refuses_http() {
    assert_eq!(
        object_storage_findings("token_service = \"https://sts.example.test\""),
        Vec::new()
    );
    assert_eq!(
        object_storage_findings("token_service = \"http://sts.example.test\""),
        one("/storage/token_service", &["https"])
    );
}

#[test]
fn cfg_1_7_a_bucket_and_a_region_are_1_to_63_lower_case_characters() {
    let longest = "a".repeat(63);
    let too_long = "a".repeat(64);
    for key in ["bucket", "region"] {
        for accepted in ["a", longest.as_str(), "eu-west-1", "my.bucket-2"] {
            assert_eq!(
                findings(&storage_name_file(key, accepted)),
                Vec::new(),
                "{key} {accepted}"
            );
        }
        for refused in ["", too_long.as_str(), "EU", "a_b", "a b"] {
            assert_eq!(
                findings(&storage_name_file(key, refused)),
                one(&format!("/storage/{key}"), &["1", "63"]),
                "{key} {refused}"
            );
        }
    }
}

#[test]
fn cfg_1_7_a_prefix_is_empty_or_an_object_name_of_at_most_256_characters() {
    let longest = "a".repeat(256);
    for accepted in ["", "a", "a/b.c_d-e", "ceyx/production", longest.as_str()] {
        let text = object_storage_file(&format!("prefix = \"{accepted}\""));
        assert_eq!(findings(&text), Vec::new(), "{accepted}");
    }
    let too_long = "a".repeat(257);
    for refused in [
        too_long.as_str(),
        "a//b",
        "/a",
        "a/",
        ".a",
        "a/.b",
        "A",
        "a b",
    ] {
        let text = object_storage_file(&format!("prefix = \"{refused}\""));
        assert_eq!(
            findings(&text),
            one("/storage/prefix", &["0", "256"]),
            "{refused}"
        );
    }
}

/// The file of a local folder written as `folder` (a TOML value).
fn folder_text(folder: &str) -> String {
    format!("[storage]\nfolder = {folder}\n")
}

/// A file that uses a local folder, with `observability` as its table `observability`.
fn observability_text(observability: &str) -> String {
    format!("{}[observability]\n{observability}\n", folder_file(""))
}

/// An object storage file whose `bucket` or `region`, as `key` says, is `written`.
fn storage_name_file(key: &str, written: &str) -> String {
    let bucket = if key == "bucket" { written } else { "ceyx" };
    let mut text =
        format!("[storage]\nendpoint = \"https://s3.example.test\"\nbucket = \"{bucket}\"\n");
    if key == "region" {
        text = format!("{text}region = \"{written}\"\n");
    }
    text
}

/// The key `text`.
fn path(text: &str) -> KeyPath {
    KeyPath::parse(text).unwrap()
}
