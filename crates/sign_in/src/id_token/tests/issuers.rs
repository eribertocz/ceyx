//! What several issuers share nothing of: the prefix of the groups of each (REL-5.3), and the
//! issuer a logout token states, which only picks the entry it is checked against (REL-5.6).

use ceyx_contracts::document::Node;
use ceyx_roles::Groups;

use crate::attempt::SecretText;
use crate::id_token::{MOST_TOKEN_BYTES, prefixed_groups, stated_issuer};

/// The groups `names`.
fn groups(names: &[&str]) -> Groups {
    let items = names.iter().map(|name| Node::Text((*name).to_owned()));
    Groups::from_claim(Some(&Node::List(items.collect())))
}

/// The issuer the token `text` states.
fn stated_by(text: &str) -> Option<String> {
    stated_issuer(&SecretText::new(text.to_owned()))
}

#[test]
fn rel_5_3_each_group_is_read_with_the_prefix_of_its_entry_and_as_sent_without_one() {
    let sent = groups(&["admins", "", "partner/admins"]);
    assert_eq!(
        prefixed_groups(sent.clone(), "partner/"),
        groups(&["partner/admins", "partner/", "partner/partner/admins"])
    );
    assert_eq!(prefixed_groups(sent.clone(), ""), sent);
    assert!(prefixed_groups(groups(&[]), "partner/").is_empty());
}

#[test]
fn rel_5_6_the_issuer_a_token_states_is_read_from_its_payload_and_nothing_else() {
    // {"iss":"https://a.example"}, {"iss":7}, {"sub":"a"}, two "iss", and no object.
    let stated = "eyJpc3MiOiJodHRwczovL2EuZXhhbXBsZSJ9";
    assert_eq!(
        stated_by(&format!("any.{stated}.any")).as_deref(),
        Some("https://a.example")
    );
    for payload in [
        "eyJpc3MiOjd9",
        "eyJzdWIiOiJhIn0",
        "eyJpc3MiOiJhIiwiaXNzIjoiYiJ9",
        "W10",
        "%%",
        "",
    ] {
        assert_eq!(stated_by(&format!("any.{payload}.any")), None, "{payload}");
    }
    for text in [
        String::new(),
        stated.to_owned(),
        format!("any.{stated}"),
        format!("any.{stated}.any.any"),
        format!("any.{stated}.{}", "a".repeat(MOST_TOKEN_BYTES)),
    ] {
        assert_eq!(stated_by(&text), None);
    }
}
