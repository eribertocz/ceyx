//! The registry of 0.3.0: the keys of the library, the shareable groups and the signing keys
//! (CFG-3.8, CFG-3.23, CFG-5.15, CFG-6, CFG-7, ROL-1.5).

mod groups;
mod keys;
mod signing;

use super::version_0_2_0::file as file_0_2_0;
use crate::{Configuration, ConfigurationRefusal, Registry, read};

/// The line of `keys.signing` of the minimal file of 0.3.0.
const SIGNING: &str = "signing = [{ file = \"/run/ceyx/signing.pem\" }]";

/// The minimal file of 0.3.0, the minimal file of 0.2.0 with `keys.signing`, with `changes`
/// as the minimal file of 0.2.0 takes them.
fn file(changes: &[(&'static str, &str)]) -> String {
    let mut all = vec![("keys", SIGNING)];
    all.extend_from_slice(changes);
    file_0_2_0(&all)
}

/// `text` read against the registry of 0.3.0.
fn read_0_3_0(text: &str) -> Result<Configuration, ConfigurationRefusal> {
    read(text, &Registry::installation_0_3_0())
}

/// The findings of the minimal file of 0.3.0 with `changes`, as (place, accepted), in their
/// order; empty when it is valid. Every one is `CYX_ADM_CONFIG_INVALID`.
fn changed(changes: &[(&'static str, &str)]) -> Vec<(String, Vec<String>)> {
    read_0_3_0(&file(changes)).map_or_else(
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

/// One finding at `place`, accepting `accepted`.
fn one(place: &str, accepted: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(
        place.to_owned(),
        accepted.iter().map(|text| (*text).to_owned()).collect(),
    )]
}

/// The effective configuration of the minimal file of 0.3.0 with `changes`, as TOML.
fn effective(changes: &[(&'static str, &str)]) -> toml::Table {
    crate::effective_text(&read_0_3_0(&file(changes)).unwrap())
        .parse()
        .unwrap()
}

/// The TOML value `text`.
fn value(text: &str) -> toml::Value {
    format!("v = {text}").parse::<toml::Table>().unwrap()["v"].clone()
}
