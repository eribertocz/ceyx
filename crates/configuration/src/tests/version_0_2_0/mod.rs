//! The registry of 0.2.0: its keys, the forms of CFG-1.7 it brings, the rules of CFG-1.9
//! and CFG-3.11, and the forms of its secrets (CFG-2.14, CFG-3.24, CFG-3.25).

mod brand;
mod forms;
mod keys;
mod rules;
pub(super) mod secrets;

use super::installation::absolute;
use crate::{Configuration, ConfigurationRefusal, Registry, read};

/// The tables of a minimal valid file of 0.2.0, each with its lines, in their order.
fn minimal_tables() -> Vec<(&'static str, Vec<String>)> {
    let lines = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();
    vec![
        (
            "storage",
            vec![format!("folder = {}", absolute("srv/ceyx"))],
        ),
        (
            "server",
            lines(&[
                "address = \"https://ceyx.example.com\"",
                "tls_certificate = { file = \"/run/ceyx/certificate.pem\" }",
                "tls_key = { file = \"/run/ceyx/key.pem\" }",
            ]),
        ),
        (
            "identity",
            lines(&[
                "issuer = \"https://id.example.com\"",
                "client_id = \"ceyx\"",
                "client_secret = { env = \"CEYX_CLIENT_SECRET\" }",
            ]),
        ),
        (
            "keys",
            lines(&["sessions = [{ env = \"CEYX_SESSION_KEY\" }]"]),
        ),
        (
            "accipiter",
            lines(&["resource = \"https://accipiter.example.com\""]),
        ),
    ]
}

/// The minimal file of 0.2.0 with `changes`, each a table and a line: `key = value` writes
/// the key in place of the line of the same key, `-key` takes the key away, `-` takes the
/// whole table away. A table not in the minimal file is added.
pub(super) fn file(changes: &[(&'static str, &str)]) -> String {
    let mut tables = minimal_tables();
    for (table, change) in changes {
        if *change == "-" {
            tables.retain(|(name, _)| name != table);
            continue;
        }
        if !tables.iter().any(|(name, _)| name == table) {
            tables.push((table, Vec::new()));
        }
        let Some((_, lines)) = tables.iter_mut().find(|(name, _)| name == table) else {
            continue;
        };
        let key = change
            .trim_start_matches('-')
            .split(" = ")
            .next()
            .unwrap_or_default();
        lines.retain(|line| line.split(" = ").next() != Some(key));
        if !change.starts_with('-') {
            lines.push((*change).to_owned());
        }
    }
    tables
        .into_iter()
        .map(|(table, lines)| format!("[{table}]\n{}\n", lines.join("\n")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `text` read against the registry of 0.2.0.
fn read_0_2_0(text: &str) -> Result<Configuration, ConfigurationRefusal> {
    read(text, &Registry::installation_0_2_0())
}

/// The findings of `text` read against the registry of 0.2.0, as (place, accepted), in their
/// order; empty when it is valid. Every one is `CYX_ADM_CONFIG_INVALID`.
fn findings(text: &str) -> Vec<(String, Vec<String>)> {
    read_0_2_0(text).map_or_else(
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

/// The findings of the minimal file with `changes`.
fn changed(changes: &[(&'static str, &str)]) -> Vec<(String, Vec<String>)> {
    findings(&file(changes))
}

/// The places of the findings of the minimal file with `changes`.
fn places(changes: &[(&'static str, &str)]) -> Vec<String> {
    changed(changes)
        .into_iter()
        .map(|(place, _)| place)
        .collect()
}

/// One finding at `place`, accepting `accepted`.
fn one(place: &str, accepted: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(
        place.to_owned(),
        accepted.iter().map(|text| (*text).to_owned()).collect(),
    )]
}
