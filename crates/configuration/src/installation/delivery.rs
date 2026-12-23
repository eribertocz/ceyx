//! The registry of 0.4.0 (REL-3): the keys an installer binds, the issuer entries, the roles by
//! group and the keys that leave.

use std::collections::BTreeMap;
use std::net::IpAddr;

use super::content::ACCIPITER;
use super::library::{KEYS_REQUIRED, keys_of_0_3_0};
use super::people::{CLIENT_PROOFS, IDENTITY, KEYS};
use super::server::{SERVER, is_development, not_local};
use super::{
    complete_storage, cross_rules_with, missing_tables, required_tables_of_0_2_0, server, sorted,
    spec,
};
use crate::configuration::Configuration;
use crate::finding::{ConfigurationCode, Finding};
use crate::forms::is_loopback;
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::registry::{LeavingKey, Registry};

/// The key of the issuer entries (REL-3.4).
const ISSUERS: &str = "issuers";
/// The most issuer entries (REL-3.1).
const MOST_ISSUERS: u32 = 8;
/// The address the server listens on when the file leaves it out (REL-3.1).
const DEFAULT_LISTEN_ADDRESS: &str = "127.0.0.1";
/// The port the server listens on when the file leaves it out (REL-3.1).
const DEFAULT_LISTEN_PORT: i64 = 8_443;
/// The roles a group may be given, in their order (REL-3.5).
const ROLES: [&str; 3] = ["administrator", "author", "reader"];
/// The most groups of `roles.mapping` (REL-3.5).
const MOST_MAPPED_GROUPS: u32 = 1_000;
/// The most keys of `keys.sessions` and of `keys.signing` (CFG-3.23, CFG-3.24).
const MOST_KEYS: u32 = 4;
/// The keys of `identity` that move, under the same name, to the first issuer entry (REL-3.9).
const MOVED_TO_ENTRY: [&str; 8] = [
    "issuer",
    "client_id",
    "client_secret",
    "client_key",
    "algorithms",
    "logout_hint",
    "groups_claim",
    "groups_from",
];

impl Registry {
    /// The registry of 0.4.0: that of 0.3.0 with the keys of REL-3.1 new or changed, without
    /// those of REL-3.9, and with the rules of CFG-1.8, CFG-1.9, CFG-3.11 and REL-3.8, in their
    /// order.
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let file = "[identity]\nissuer = \"https://id.example.com\"\n";
    /// let refused = read(file, &Registry::installation_0_4_0()).unwrap_err();
    /// let [finding] = refused.findings() else {
    ///     panic!("one finding");
    /// };
    /// assert_eq!(finding.place(), "/identity/issuer");
    /// assert_eq!(finding.accepted(), ["/identity/issuers/0/issuer"]);
    /// ```
    #[must_use]
    pub fn installation_0_4_0() -> Self {
        let leaving = leaving_keys();
        let entering = [server_keys(), other_keys()].concat();
        let mut keys = keys_of_0_3_0();
        keys.retain(|kept| {
            !entering.iter().any(|spec| spec.path == kept.path)
                && !leaving.iter().any(|key| key.path == kept.path)
        });
        keys.extend(entering);
        let mut rules = cross_rules_with(
            tables_of_0_4_0_are_written,
            each_entry_proves_itself,
            server::development_address_is_local,
        );
        rules.extend([
            accipiter_is_named,
            development_listens_locally,
            one_entry_is_served,
        ]);
        let mut required_tables = required_tables_of_0_2_0();
        required_tables.retain(|table| *table != ACCIPITER);
        Self::of_version(
            sorted(keys),
            rules,
            vec![complete_storage, complete_accipiter],
            required_tables,
        )
        .with_leaving(leaving)
    }
}

/// The new and changed keys of `server` (REL-3.1).
fn server_keys() -> Vec<KeySpec> {
    let server = |key, kind, default| spec(KeyPath::known(SERVER, key), kind, default);
    vec![
        server(
            "listen_address",
            ValueKind::IpAddress,
            KeyDefault::Constant(Value::Text(DEFAULT_LISTEN_ADDRESS.to_owned())),
        ),
        server(
            "listen_port",
            ValueKind::Integer {
                least: 1,
                most: i64::from(u16::MAX),
            },
            KeyDefault::Constant(Value::Integer(DEFAULT_LISTEN_PORT)),
        ),
        server(
            "tls_certificate",
            ValueKind::PathOrSecret,
            KeyDefault::Required,
        ),
        server("tls_key", ValueKind::PathOrSecret, KeyDefault::Required),
        server("trusted_authorities", ValueKind::Path, KeyDefault::Optional),
    ]
}

/// The new and changed keys of `identity`, `roles`, `keys` and `accipiter` (REL-3.1). The
/// default of `accipiter.resource` is computed ([`complete_accipiter`]), and `accipiter.address`
/// is required as [`accipiter_is_named`] says.
fn other_keys() -> Vec<KeySpec> {
    let accipiter = |key, kind, default| spec(KeyPath::known(ACCIPITER, key), kind, default);
    let secrets = |key| {
        spec(
            KeyPath::known(KEYS, key),
            ValueKind::Secrets { most: MOST_KEYS },
            KeyDefault::Required,
        )
    };
    vec![
        spec(
            KeyPath::known(IDENTITY, ISSUERS),
            ValueKind::List {
                item: Box::new(ValueKind::IssuerEntry),
                least: 1,
                most: MOST_ISSUERS,
            },
            KeyDefault::Required,
        ),
        spec(
            KeyPath::known("roles", "mapping"),
            ValueKind::Mapping {
                words: &ROLES,
                most: MOST_MAPPED_GROUPS,
            },
            KeyDefault::Constant(Value::Mapping(BTreeMap::new())),
        ),
        secrets("sessions"),
        secrets("signing"),
        accipiter("address", ValueKind::HttpsAddress, KeyDefault::Optional),
        accipiter(
            "resource",
            ValueKind::Text { least: 1, most: 64 },
            KeyDefault::Optional,
        ),
        accipiter("version", ValueKind::Version, KeyDefault::Optional),
    ]
}

/// The keys of 0.3.0 that leave, each with the places of the keys that replace it (REL-3.9).
fn leaving_keys() -> Vec<LeavingKey> {
    let of_entry = |key| LeavingKey {
        path: KeyPath::known(IDENTITY, key),
        replaced_by: vec![pointer(&[IDENTITY, ISSUERS, "0", key])],
    };
    let listen = LeavingKey {
        path: KeyPath::known(SERVER, "listen"),
        replaced_by: ["listen_address", "listen_port"]
            .map(|key| pointer(&[SERVER, key]))
            .to_vec(),
    };
    std::iter::once(listen)
        .chain(MOVED_TO_ENTRY.map(of_entry))
        .collect()
}

/// Rule 1 of CFG-1.9 in 0.4.0: `identity` requires `issuers` and `keys` its two keys. The table
/// `accipiter` may be left out (REL-3.9).
fn tables_of_0_4_0_are_written(configuration: &Configuration) -> Vec<Finding> {
    missing_tables(
        configuration,
        &[
            (SERVER, &server::REQUIRED),
            (IDENTITY, &[ISSUERS]),
            (KEYS, &KEYS_REQUIRED),
        ],
    )
}

/// `accipiter.address` is required when the table `accipiter` is written (CFG-1.3), unless it
/// writes `resource`, all a file of 0.3.0 holds there: such a file needs no other key (REL-3.9).
fn accipiter_is_named(configuration: &Configuration) -> Vec<Finding> {
    let written = |key| configuration.is_written(&KeyPath::known(ACCIPITER, key));
    if configuration.is_table_written(ACCIPITER) && !written("address") && !written("resource") {
        let address = KeyPath::known(ACCIPITER, "address");
        vec![Finding::invalid(&address, Vec::new())]
    } else {
        Vec::new()
    }
}

/// Rule 2 of CFG-1.9 for each issuer entry (REL-3.4): exactly one of `client_secret` and
/// `client_key` is written; otherwise the finding is at the entry.
fn each_entry_proves_itself(configuration: &Configuration) -> Vec<Finding> {
    configuration
        .issuers()
        .enumerate()
        .filter(|(_, entry)| entry.client_secret().is_some() == entry.client_key().is_some())
        .map(|(index, _)| at_entry(index, CLIENT_PROOFS.map(str::to_owned).to_vec()))
        .collect()
}

/// REL-3.8: in development mode, `server.listen_address` is an address of `127.0.0.0/8` or
/// `::1`.
fn development_listens_locally(configuration: &Configuration) -> Vec<Finding> {
    let path = KeyPath::known(SERVER, "listen_address");
    let is_local = configuration
        .text(&path)
        .and_then(|text| text.parse::<IpAddr>().ok())
        .is_none_or(is_loopback);
    if is_development(configuration) && !is_local {
        vec![not_local(&path)]
    } else {
        Vec::new()
    }
}

/// A server signs people in with the first issuer entry only, so a second one is refused at its
/// place rather than left without use. The area "Sign-in" of 0.4.0 (REL-5) takes this rule
/// away.
fn one_entry_is_served(configuration: &Configuration) -> Vec<Finding> {
    if configuration.issuers().count() > 1 {
        vec![at_entry(1, Vec::new())]
    } else {
        Vec::new()
    }
}

/// The default of `accipiter.resource`: the value of `accipiter.address` (REL-3.1).
fn complete_accipiter(configuration: &mut Configuration) {
    let resource = KeyPath::known(ACCIPITER, "resource");
    let address = configuration.address(&KeyPath::known(ACCIPITER, "address"));
    if let (None, Some(address)) = (configuration.value(&resource), address) {
        let address = Value::Text(address.to_owned());
        configuration.set(resource, address);
    }
}

/// The finding at the issuer entry `index`, accepting `accepted`.
fn at_entry(index: usize, accepted: Vec<String>) -> Finding {
    let place = pointer(&[IDENTITY, ISSUERS, &index.to_string()]);
    Finding::new(ConfigurationCode::ConfigInvalid, place, accepted)
}
