//! The registry of 0.4.0: the keys `ornis` binds, the issuer entries, the roles by group, the
//! keys made by an installer and the keys that leave (REL-3, REL-2.4).

mod issuers;
mod keys;
mod leaving;
mod listening;
mod roles;
mod secrets;

use super::installation::absolute;
use super::version_0_2_0::file as file_0_2_0;
use crate::{Configuration, ConfigurationRefusal, KeyPath, Registry, read};

/// The issuer entry of the minimal file, without its braces.
const ENTRY: &str = "id = \"people\", issuer = \"https://id.example.com\", client_id = \"ceyx\", \
                     client_secret = { file = \"/run/ceyx/client.secret\" }";

/// The minimal file of 0.4.0, which holds only keys of REL-2.3 and `storage.folder`, with
/// `changes` as the minimal file of 0.2.0 takes them.
pub(super) fn file(changes: &[(&'static str, &str)]) -> String {
    let issuers = format!("issuers = [{{ {ENTRY} }}]");
    let certificate = format!("tls_certificate = {}", absolute("run/ceyx/certificate.pem"));
    let key = format!("tls_key = {}", absolute("run/ceyx/key.pem"));
    let mut all = vec![
        ("server", certificate.as_str()),
        ("server", key.as_str()),
        ("identity", "-issuer"),
        ("identity", "-client_id"),
        ("identity", "-client_secret"),
        ("identity", issuers.as_str()),
        ("keys", "sessions = { file = \"/run/ceyx/sessions.key\" }"),
        ("keys", "signing = { file = \"/run/ceyx/signing.key\" }"),
        ("accipiter", "-resource"),
        ("accipiter", "address = \"https://accipiter.example.com\""),
    ];
    all.extend_from_slice(changes);
    file_0_2_0(&all)
}

/// The key `text`.
fn key(text: &str) -> KeyPath {
    KeyPath::parse(text).unwrap()
}

/// `text` read against the registry of 0.4.0.
fn read_0_4_0(text: &str) -> Result<Configuration, ConfigurationRefusal> {
    read(text, &Registry::installation_0_4_0())
}

/// The findings of `text`, as (place, accepted), in their order; empty when it is valid. Every
/// one is `CYX_ADM_CONFIG_INVALID`.
fn findings(text: &str) -> Vec<(String, Vec<String>)> {
    read_0_4_0(text).map_or_else(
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

/// One finding at `place`, accepting `accepted`.
fn one(place: &str, accepted: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(
        place.to_owned(),
        accepted.iter().map(|text| (*text).to_owned()).collect(),
    )]
}

/// The effective configuration of the minimal file with `changes`, as TOML.
fn effective(changes: &[(&'static str, &str)]) -> toml::Table {
    crate::effective_text(&read_0_4_0(&file(changes)).unwrap())
        .parse()
        .unwrap()
}

/// The TOML value `text`.
fn value(text: &str) -> toml::Value {
    format!("v = {text}").parse::<toml::Table>().unwrap()["v"].clone()
}
