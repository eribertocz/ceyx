//! The hash of the configuration a sign of life carries (STO-7.5, CFG-1.5, CFG-2.15).

use ceyx_configuration::{Registry, read, read_secrets};

use super::{SESSION_KEY, Secrets, configuration_text, folder, secrets};
use crate::server::configuration_hash::configuration_hash;

/// The hash of the configuration of the tests with `from` written as `to`, its secrets those of
/// the tests with `session_key` as `SESSION_KEY`.
fn hash(from: &str, to: &str, session_key: &'static str) -> String {
    let folder = folder("configuration-hash");
    let text = configuration_text(&folder, 8443);
    assert!(text.contains(from), "{from}");
    let configuration = read(&text.replace(from, to), &Registry::installation_0_3_0()).unwrap();
    let mut values = secrets().0;
    values.insert("SESSION_KEY", session_key);
    let secrets = read_secrets(&configuration, &Secrets(values)).unwrap();
    let hash = configuration_hash(&configuration, &secrets).unwrap();
    hash.as_str().to_owned()
}

#[test]
fn sto_7_5_the_hash_leaves_out_the_name_and_tells_a_setting_and_a_key_apart() {
    let same = hash("[server]\n", "[server]\n", SESSION_KEY);
    assert_eq!(
        same,
        hash("[server]\n", "[server]\nname = \"other\"\n", SESSION_KEY)
    );
    assert_ne!(same, hash("drain = \"5s\"", "drain = \"6s\"", SESSION_KEY));
    assert_ne!(
        same,
        hash(
            "[server]\n",
            "[server]\n",
            "303132333435363738393a3b3c3d3e3f202122232425262728292a2b2c2d2e2f"
        )
    );
}
