//! The keys of 0.3.0 that leave in 0.4.0, each refused with the key that replaces it (REL-3.9).

use super::super::version_0_2_0::file as file_0_2_0;
use super::{changed, findings, one};
use crate::{Registry, read};

/// Every key of REL-3.9 written in a valid file of 0.3.0, the two proofs of the client apart.
const LEAVING: [(&str, &str); 7] = [
    ("server", "listen = \"127.0.0.1:8443\""),
    ("identity", "algorithms = [\"ES256\"]"),
    ("identity", "logout_hint = true"),
    ("identity", "groups_claim = \"MARKED\""),
    ("identity", "groups_from = \"userinfo\""),
    ("keys", "signing = [{ file = \"/run/ceyx/signing.pem\" }]"),
    ("roles", "readers = [\"everyone\"]"),
];

/// The finding at the key `name` of `identity`, naming the key of the first entry.
fn of_identity(name: &str) -> Vec<(String, Vec<String>)> {
    one(
        &format!("/identity/{name}"),
        &[&format!("/identity/issuers/0/{name}")],
    )
}

/// The finding at `server.listen`.
fn of_listen() -> Vec<(String, Vec<String>)> {
    one(
        "/server/listen",
        &["/server/listen_address", "/server/listen_port"],
    )
}

#[test]
fn rel_3_9_test_case_13_a_file_of_0_3_0_gives_one_finding_for_each_key_that_leaves() {
    let text = file_0_2_0(&LEAVING);
    assert!(read(&text, &Registry::installation_0_3_0()).is_ok());
    let expected = [
        of_identity("algorithms"),
        of_identity("client_id"),
        of_identity("client_secret"),
        of_identity("groups_claim"),
        of_identity("groups_from"),
        of_identity("issuer"),
        of_identity("logout_hint"),
        of_listen(),
    ]
    .concat();
    assert_eq!(findings(&text), expected);
}

#[test]
fn rel_3_9_the_client_key_leaves_too() {
    let mut changes = LEAVING.to_vec();
    changes.push(("identity", "-client_secret"));
    changes.push((
        "identity",
        "client_key = { file = \"/run/ceyx/client.pem\" }",
    ));
    let found = findings(&file_0_2_0(&changes));
    assert!(found.contains(&of_identity("client_key")[0]));
    assert_eq!(found.len(), 8);
}

#[test]
fn rel_3_9_a_key_that_leaves_is_refused_beside_the_one_that_replaces_it() {
    assert_eq!(
        changed(&[("server", "listen = \"127.0.0.1:8443\"")]),
        of_listen()
    );
    assert_eq!(
        changed(&[("identity", "issuer = \"https://id.example.com\"")]),
        of_identity("issuer")
    );
}

#[test]
fn rel_3_9_only_the_issuers_may_be_missing_while_a_key_that_leaves_is_written() {
    let mut changes = LEAVING.to_vec();
    changes.push(("server", "-tls_key"));
    changes.push(("keys", "-signing"));
    let found = findings(&file_0_2_0(&changes));
    assert_eq!(found.len(), 10);
    assert!(found.contains(&("/server/tls_key".to_owned(), Vec::new())));
    assert!(found.contains(&("/keys/signing".to_owned(), Vec::new())));
    let only_listen = [
        ("server", "listen = \"127.0.0.1:8443\""),
        ("identity", "-issuers"),
        ("identity", "other = 1"),
    ];
    let found = changed(&only_listen);
    assert!(found.contains(&("/identity/issuers".to_owned(), Vec::new())));
}

#[test]
fn rel_3_9_what_else_is_wrong_in_the_file_is_told_too() {
    let mut changes = LEAVING.to_vec();
    changes.push(("session", "idel = \"2h\""));
    let found = findings(&file_0_2_0(&changes));
    assert_eq!(found.len(), 9);
    assert_eq!(found[8], ("/session/idel".to_owned(), Vec::new()));
}

/// The installation guide (ADM-9.1).
const GUIDE: &str = include_str!("../../../../../docs/installation.md");

/// The configurations the guide writes, in their order, their paths absolute on this platform.
fn of_the_guide() -> Vec<String> {
    let absolute = if cfg!(windows) { "\"C:/" } else { "\"/" };
    GUIDE
        .replace("\r\n", "\n")
        .split("```toml\n")
        .skip(1)
        .filter_map(|block| block.split("```").next())
        .map(|text| text.replace("\"/", absolute))
        .collect()
}

#[test]
fn rel_3_9_the_guide_shows_one_installation_in_0_3_0_and_in_0_4_0() {
    let files = of_the_guide();
    let [minimal, before, now] = files.as_slice() else {
        panic!("three configurations");
    };
    assert!(findings(minimal).is_empty());
    assert!(read(before, &Registry::installation_0_3_0()).is_ok());
    assert!(findings(now).is_empty());
    assert_eq!(findings(before).len(), 5, "each key that leaves is told");
}
