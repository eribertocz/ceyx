//! The hash of the configuration a sign of life carries (STO-7.5, CFG-1.5, CFG-2.15).

use ceyx_configuration::{Registry, read, read_secrets};

use super::{SESSION_KEY, Secrets, configuration_text, folder, secrets};
use crate::server::configuration_hash::configuration_hash;

/// The hash of the configuration of the tests with `from` written as `to`, its secrets those of
/// the tests with `session_key` as `SESSION_KEY`, in the folder `name`, which no other test has:
/// each hash empties it.
fn hash_in(name: &str, (from, to): (&str, &str), session_key: &'static str) -> String {
    let folder = folder(name);
    let text = configuration_text(&folder, 8443);
    assert!(text.contains(from), "{from}");
    let configuration = read(&text.replace(from, to), &Registry::installation_0_4_0()).unwrap();
    let mut values = secrets().0;
    values.insert("SESSION_KEY", session_key);
    let secrets = read_secrets(&configuration, &Secrets(values)).unwrap();
    let hash = configuration_hash(&configuration, &secrets).unwrap();
    hash.as_str().to_owned()
}

#[test]
fn sto_7_5_the_hash_leaves_out_the_name_and_tells_a_setting_and_a_key_apart() {
    let hash =
        |from, to, session_key| hash_in("configuration-hash-setting", (from, to), session_key);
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

#[test]
fn sto_7_5_the_hash_tells_each_source_of_credentials_and_each_kind_of_value_apart() {
    let mut hashes: Vec<String> = [
        "\n[storage]\nendpoint = \"https://store.example\"\nbucket = \"ceyx\"\n",
        "\n[storage]\nendpoint = \"https://store.example\"\nbucket = \"ceyx\"\n\
         credentials = \"web_identity\"\n",
        "\n[storage]\nendpoint = \"https://store.example\"\nbucket = \"ceyx\"\n\
         credentials = \"instance\"\n",
        "\n[storage]\nendpoint = \"https://store.example\"\nbucket = \"ceyx\"\n\
         credentials = { file = '{FOLDER}' }\n",
    ]
    .iter()
    .map(|storage| {
        let folder = folder("configuration-hash-storage");
        let text = configuration_text(&folder, 8443);
        let server = text.find("[server]").unwrap();
        // An absolute path on every platform.
        let storage = storage.replace(
            "{FOLDER}",
            &folder.join("credentials").display().to_string(),
        );
        let text = format!("{storage}\n{}", &text[server..]);
        let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
        let secrets = read_secrets(&configuration, &secrets()).unwrap();
        let hash = configuration_hash(&configuration, &secrets).unwrap();
        hash.as_str().to_owned()
    })
    .collect();
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), 4);
}

#[test]
fn rel_3_4_rel_3_5_sto_7_5_the_hash_tells_an_issuer_entry_and_a_mapped_role_apart() {
    let hash = |from, to, session_key| hash_in("configuration-hash-entry", (from, to), session_key);
    let entry = "client_id = \"ceyx\"\n";
    let mapping = |role: &str| format!("[roles.mapping]\nstaff = \"{role}\"\n\n[keys]\n");
    let mut hashes = vec![
        hash(entry, entry, SESSION_KEY),
        hash(entry, "client_id = \"other\"\n", SESSION_KEY),
        hash(
            entry,
            "client_id = \"ceyx\"\ngroup_prefix = \"people/\"\n",
            SESSION_KEY,
        ),
        hash("[keys]\n", &mapping("reader"), SESSION_KEY),
        hash("[keys]\n", &mapping("author"), SESSION_KEY),
    ];
    hashes.sort();
    hashes.dedup();
    assert_eq!(hashes.len(), 5);
}
