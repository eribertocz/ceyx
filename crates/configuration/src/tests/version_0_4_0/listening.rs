//! Where the server listens, as `ceyx probe` reads it (REL-4.2).

use std::path::PathBuf;

use crate::{Registry, read_listening_address};

/// Where the file `name` holding `text` says that the server listens.
fn listening(name: &str, text: &str) -> Option<String> {
    let folder = std::env::temp_dir().join(format!("ceyx-listening-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path: PathBuf = folder.join(name);
    std::fs::write(&path, text).unwrap();
    let address = read_listening_address(&path, &Registry::installation_0_4_0());
    address.map(|address| address.to_string())
}

#[test]
fn rel_4_2_the_two_keys_are_read_whatever_the_rest_of_the_file_holds() {
    let text = "[server]\nlisten_address = \"192.0.2.7\"\nlisten_port = 9443\ntls_key = 3\n\
                [session]\nidle = \"never\"\n[unknown]\nkey = 1\n";
    assert_eq!(listening("both", text).as_deref(), Some("192.0.2.7:9443"));
    let defaults = listening("defaults", "[server]\naddress = 1\n");
    assert_eq!(defaults.as_deref(), Some("127.0.0.1:8443"));
    let every = listening("every", "[server]\nlisten_address = \"::\"\n");
    assert_eq!(every.as_deref(), Some("[::]:8443"));
}

#[test]
fn rel_4_2_a_file_that_does_not_say_where_gives_nothing() {
    for (name, text) in [
        ("not-toml", "this is = not = toml"),
        ("empty", ""),
        ("no-table", "server = 1\n"),
        ("name", "[server]\nlisten_address = \"localhost\"\n"),
        ("number", "[server]\nlisten_address = 1\n"),
        ("zero", "[server]\nlisten_port = 0\n"),
        ("large", "[server]\nlisten_port = 65536\n"),
        ("text", "[server]\nlisten_port = \"8443\"\n"),
    ] {
        assert_eq!(listening(name, text), None, "{name}");
    }
    let absent = std::env::temp_dir().join("ceyx-listening-absent.toml");
    assert_eq!(
        read_listening_address(&absent, &Registry::installation_0_4_0()),
        None
    );
}
