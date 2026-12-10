//! The effective configuration (CFG-1.6).

use super::{read, registry};
use crate::{Registry, effective_text};

#[test]
fn cfg_1_6_the_effective_configuration_is_ordered_and_without_secrets() {
    let configuration = read("identity.client_secret = { env = \"S\" }\n", &registry()).unwrap();
    let text = effective_text(&configuration);
    assert_eq!(text, effective_text(&configuration));
    let expected = "[identity]\n\
        client_secret = { env = \"S\" }\n\
        \n\
        [limits]\n\
        panel_calls = 2\n\
        \n\
        [maps]\n\
        boundary_set_size = \"50MiB\"\n\
        \n\
        [roles]\n\
        authors = []\n\
        \n\
        [server]\n\
        name = \"ceyx\"\n\
        \n\
        [session]\n\
        idle = \"2h\"\n\
        longest = \"12h\"\n\
        \n\
        [storage]\n\
        addressing = \"path\"\n";
    assert_eq!(text, expected);
    assert!(!text.contains("address ="));
}

#[test]
fn cfg_1_6_a_value_is_written_as_read() {
    let text = "[server]\naddress = \"https://ceyx.example\"\n[session]\nidle = \"1440m\"\nlongest = \"1d\"\n[roles]\nauthors = [\"a\", \"b\"]\n[identity]\nclient_secret = { file = \"/run/s\" }\n";
    let effective = effective_text(&read(text, &registry()).unwrap());
    assert!(effective.contains("idle = \"1440m\"\n"));
    assert!(effective.contains("authors = [\"a\", \"b\"]\n"));
    assert!(effective.contains("client_secret = { file = \"/run/s\" }\n"));
    assert_eq!(
        read(&effective, &registry())
            .map(|again| effective_text(&again))
            .ok(),
        Some(effective)
    );
}

#[test]
fn cfg_1_6_the_installation_writes_an_empty_document() {
    let configuration = read("", &Registry::installation()).unwrap();
    assert_eq!(effective_text(&configuration), "");
}
