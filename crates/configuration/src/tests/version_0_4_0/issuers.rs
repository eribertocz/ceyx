//! The issuer entries of `identity.issuers` (REL-3.4, REL-5.1).

use super::{ENTRY, changed, effective, file, key, one, read_0_4_0, value};
use crate::{IssuerEntry, Value};

/// A second entry, which shares nothing with that of the minimal file.
const SECOND: &str = "id = \"partner\", issuer = \"https://id.example.org\", \
                      client_id = \"ceyx\", client_secret = { env = \"PARTNER\" }";

/// The findings of `identity.issuers` holding the entries `entries`, each without its braces.
fn written(entries: &[&str]) -> Vec<(String, Vec<String>)> {
    let items: Vec<String> = entries
        .iter()
        .map(|entry| format!("{{ {entry} }}"))
        .collect();
    changed(&[("identity", &format!("issuers = [{}]", items.join(", ")))])
}

/// The entry of the minimal file with `more` after its keys.
fn entry(more: &str) -> IssuerEntry {
    let line = format!("issuers = [{{ {ENTRY}{more} }}]");
    let configuration = read_0_4_0(&file(&[("identity", &line)])).unwrap();
    match &configuration.list(&key("identity.issuers")).unwrap()[0] {
        Value::IssuerEntry(entry) => (**entry).clone(),
        other => panic!("not an issuer entry: {other:?}"),
    }
}

#[test]
fn rel_3_4_an_entry_has_the_defaults_of_the_keys_of_identity() {
    let entry = entry("");
    assert_eq!(entry.id().as_str(), "people");
    assert_eq!(entry.name(), "id.example.com", "the host of its issuer");
    assert_eq!(entry.issuer(), "https://id.example.com");
    assert_eq!(entry.client_id(), "ceyx");
    assert!(entry.client_secret().is_some());
    assert!(entry.client_key().is_none());
    assert_eq!(entry.algorithms(), ["RS256", "PS256", "ES256", "EdDSA"]);
    assert!(!entry.accepts_logout_hint());
    assert_eq!(entry.groups_claim(), "groups");
    assert_eq!(entry.groups_from(), "id_token");
    assert_eq!(entry.group_prefix(), "");
}

#[test]
fn rel_3_4_an_entry_holds_each_key_it_writes() {
    let entry = entry(
        ", name = \"People\", algorithms = [\"ES256\"], logout_hint = true, \
         groups_claim = \"roles\", groups_from = \"userinfo\", group_prefix = \"people/\"",
    );
    assert_eq!(entry.name(), "People");
    assert_eq!(entry.algorithms(), ["ES256"]);
    assert!(entry.accepts_logout_hint());
    assert_eq!(entry.groups_claim(), "roles");
    assert_eq!(entry.groups_from(), "userinfo");
    assert_eq!(entry.group_prefix(), "people/");
}

#[test]
fn rel_3_4_the_effective_configuration_shows_the_whole_entry() {
    let expected = format!(
        "[{{ algorithms = [\"RS256\", \"PS256\", \"ES256\", \"EdDSA\"], {ENTRY}, \
         group_prefix = \"\", groups_claim = \"groups\", groups_from = \"id_token\", \
         logout_hint = false, name = \"id.example.com\" }}]"
    );
    assert_eq!(effective(&[])["identity"]["issuers"], value(&expected));
}

#[test]
fn rel_3_4_test_case_10_no_two_entries_have_one_id_or_one_issuer() {
    let same_id = SECOND.replace("partner", "people");
    assert_eq!(
        written(&[ENTRY, &same_id]),
        one("/identity/issuers/1/id", &[])
    );
    let same_issuer = SECOND.replace("id.example.org", "id.example.com");
    assert_eq!(
        written(&[ENTRY, &same_issuer]),
        one("/identity/issuers/1/issuer", &[])
    );
    assert_eq!(
        written(&[ENTRY, ENTRY]),
        [
            one("/identity/issuers/1/id", &[]),
            one("/identity/issuers/1/issuer", &[])
        ]
        .concat()
    );
}

#[test]
fn rel_3_4_test_case_10_there_are_from_1_to_8_entries() {
    let entries = |count: usize| -> Vec<String> {
        (0..count)
            .map(|index| {
                SECOND
                    .replace("partner", &format!("partner_{index}"))
                    .replace("id.example.org", &format!("id{index}.example.org"))
            })
            .collect()
    };
    let nine = entries(9);
    let nine: Vec<&str> = nine.iter().map(String::as_str).collect();
    assert_eq!(written(&nine), one("/identity/issuers", &["8"]));
    assert_eq!(written(&[]), one("/identity/issuers", &[]));
    let eight = entries(8);
    let eight: Vec<&str> = eight.iter().map(String::as_str).collect();
    assert_eq!(written(&eight), []);
}

#[test]
fn rel_5_1_several_valid_entries_are_accepted_in_their_order() {
    let line = format!("issuers = [{{ {ENTRY} }}, {{ {SECOND} }}]");
    let configuration = read_0_4_0(&file(&[("identity", &line)])).unwrap();
    let ids: Vec<&str> = configuration
        .issuers()
        .map(|entry| entry.id().as_str())
        .collect();
    assert_eq!(ids, ["people", "partner"]);
}

#[test]
fn rel_3_4_an_entry_is_a_table_with_its_required_keys() {
    let required = ["client_id", "id", "issuer"];
    assert_eq!(
        changed(&[("identity", "issuers = [\"https://id.example.com\"]")]),
        one("/identity/issuers/0", &required)
    );
    assert_eq!(
        written(&["client_secret = { env = \"S\" }"]),
        [
            one("/identity/issuers/0/client_id", &[]),
            one("/identity/issuers/0/id", &[]),
            one("/identity/issuers/0/issuer", &[]),
        ]
        .concat()
    );
    assert_eq!(
        written(&[&format!("{ENTRY}, \"cli/ent\" = 1")]),
        one("/identity/issuers/0/cli~1ent", &[])
    );
}

#[test]
fn rel_3_4_each_key_of_an_entry_has_its_form_and_no_value_is_written() {
    let four = ["RS256", "PS256", "ES256", "EdDSA"];
    let long_prefix = format!("group_prefix = \"{}\"", "p".repeat(65));
    let cases: [(&str, &str, &[&str]); 9] = [
        ("name = \"\"", "name", &["1", "64"]),
        ("algorithms = [\"HS256\"]", "algorithms/0", &four),
        ("algorithms = []", "algorithms", &four),
        ("logout_hint = \"yes\"", "logout_hint", &["false", "true"]),
        ("groups_claim = \"\"", "groups_claim", &["1", "64"]),
        (
            "groups_from = \"both\"",
            "groups_from",
            &["id_token", "userinfo"],
        ),
        (&long_prefix, "group_prefix", &["0", "64"]),
        ("client_key = \"MARKED\"", "client_key", &["env", "file"]),
        (
            "client_key = { path = \"/x\" }",
            "client_key",
            &["env", "file"],
        ),
    ];
    for (more, name, accepted) in cases {
        let place = format!("/identity/issuers/0/{name}");
        assert_eq!(
            written(&[&format!("{ENTRY}, {more}")]),
            one(&place, accepted)
        );
    }
    for id in ["p", "People", "1people", "peo-ple", ""] {
        let wrong = ENTRY.replace("\"people\"", &format!("\"{id}\""));
        assert_eq!(
            written(&[&wrong]),
            one("/identity/issuers/0/id", &["2", "64"]),
            "{id}"
        );
    }
    let plain = ENTRY.replace("https://", "http://");
    assert_eq!(
        written(&[&plain]),
        one("/identity/issuers/0/issuer", &["https"])
    );
}

#[test]
fn rel_3_4_each_entry_proves_itself_in_exactly_one_way() {
    let proofs = ["client_secret", "client_key"];
    let both = format!("{ENTRY}, client_key = {{ env = \"K\" }}");
    assert_eq!(written(&[&both]), one("/identity/issuers/0", &proofs));
    let neither = "id = \"people\", issuer = \"https://id.example.com\", client_id = \"ceyx\"";
    assert_eq!(written(&[neither]), one("/identity/issuers/0", &proofs));
}
