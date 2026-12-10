//! The location of the store and its static keys (STO-4.17).

use std::collections::BTreeMap;

use super::{code_and_wait, name};
use crate::store::{Addressing, S3Location, StaticKeys};

/// The location of `endpoint`, bucket `ceyx`, region `us-east-1`.
fn location(endpoint: &str, prefix: &str, addressing: Addressing) -> S3Location {
    S3Location::new(endpoint, "ceyx", prefix, "us-east-1", addressing).unwrap()
}

#[test]
fn sto_4_17_virtual_host_style_puts_the_bucket_in_the_host() {
    let location = location("https://store.test", "", Addressing::VirtualHost);
    assert_eq!(
        location.address(&name("a/b")),
        "https://ceyx.store.test/a/b"
    );
}

#[test]
fn sto_4_17_path_style_puts_the_bucket_and_the_prefix_in_the_path() {
    let location = location("https://store.test:9000/", "site/x", Addressing::Path);
    assert_eq!(
        location.address(&name("a/b")),
        "https://store.test:9000/ceyx/site/x/a/b"
    );
    let location = location_with_port_virtual();
    assert_eq!(
        location.address(&name("a")),
        "http://ceyx.store.test:9000/a"
    );
}

/// A virtual-host location with a port.
fn location_with_port_virtual() -> S3Location {
    location("http://store.test:9000", "", Addressing::VirtualHost)
}

#[test]
fn sto_4_17_a_location_outside_its_form_is_internal() {
    let long = "a".repeat(64);
    let long_prefix = "a".repeat(257);
    for (endpoint, bucket, prefix, region) in [
        ("ftp://store.test", "ceyx", "", "r"),
        ("https://", "ceyx", "", "r"),
        ("https://store.test/path", "ceyx", "", "r"),
        ("https://store.test:0", "ceyx", "", "r"),
        ("https://store.test:99999", "ceyx", "", "r"),
        ("https://user@store.test", "ceyx", "", "r"),
        ("https://store.test", "", "", "r"),
        ("https://store.test", "Ceyx", "", "r"),
        ("https://store.test", long.as_str(), "", "r"),
        ("https://store.test", "ceyx", "/site", "r"),
        ("https://store.test", "ceyx", "site/", "r"),
        ("https://store.test", "ceyx", long_prefix.as_str(), "r"),
        ("https://store.test", "ceyx", "", ""),
        ("https://store.test", "ceyx", "", "us_east"),
    ] {
        let failure = S3Location::new(endpoint, bucket, prefix, region, Addressing::Path)
            .err()
            .unwrap();
        assert_eq!(
            failure.code_text(),
            "CYX_INTERNAL",
            "{endpoint} {bucket} {prefix}"
        );
    }
}

/// The keys read from the variables `pairs`.
fn from_variables(pairs: &[(&str, &str)]) -> Result<StaticKeys, ceyx_contracts::error::Failure> {
    let variables: BTreeMap<String, String> = pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    StaticKeys::from_environment(&|variable| variables.get(variable).cloned())
}

#[test]
fn sto_4_17_keys_from_the_environment() {
    let keys = from_variables(&[
        ("AWS_ACCESS_KEY_ID", "id"),
        ("AWS_SECRET_ACCESS_KEY", "secret"),
        ("AWS_SESSION_TOKEN", "token"),
    ]);
    assert!(keys.is_ok());
    assert!(from_variables(&[("AWS_ACCESS_KEY_ID", "id"), ("AWS_SECRET_ACCESS_KEY", "s")]).is_ok());
    for pairs in [
        &[("AWS_ACCESS_KEY_ID", "id")][..],
        &[("AWS_ACCESS_KEY_ID", "id"), ("AWS_SECRET_ACCESS_KEY", "")][..],
        &[("AWS_ACCESS_KEY_ID", "i d"), ("AWS_SECRET_ACCESS_KEY", "s")][..],
        &[
            ("AWS_ACCESS_KEY_ID", "id"),
            ("AWS_SECRET_ACCESS_KEY", "s"),
            ("AWS_SESSION_TOKEN", ""),
        ][..],
    ] {
        let failure = from_variables(pairs).err().unwrap();
        assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    }
}

#[test]
fn sto_4_17_keys_from_a_file_of_two_lines() {
    for text in ["id\nsecret\n", "id\nsecret", "id\r\nsecret\r\n"] {
        assert!(StaticKeys::from_file_text(text).is_ok(), "{text:?}");
    }
    for text in [
        "id\n",
        "id x\nsecret",
        "",
        "id\nsecret\n\n",
        "id\nsecret\nthird",
        "\nsecret",
        "id\nsec ret",
    ] {
        let failure = StaticKeys::from_file_text(text).err().unwrap();
        assert_eq!(
            code_and_wait(&failure),
            ("CYX_STO_UNAVAILABLE", Some(5)),
            "{text:?}"
        );
    }
}

#[test]
fn sto_4_17_the_keys_never_show_their_values() {
    let keys = StaticKeys::from_file_text("MARKED\nMARKED\n").unwrap();
    let shown = format!("{keys:?}");
    assert!(!shown.contains("MARKED"));
    assert_eq!(shown, "StaticKeys { .. }");
}
