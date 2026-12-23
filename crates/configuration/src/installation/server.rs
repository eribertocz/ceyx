//! The keys of the table `server` of 0.2.0 (CFG-2.1 to CFG-2.4, CFG-2.10 to CFG-2.15) and the
//! rules 3 and 4 of CFG-1.9 over them.

use std::net::IpAddr;

use uuid::Uuid;

use super::spec;
use crate::configuration::Configuration;
use crate::duration::{Duration, DurationUnit};
use crate::finding::Finding;
use crate::forms::{address_host, is_loopback, listening_address};
use crate::key::KeyPath;
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};

/// The table of the server (CFG-2).
pub(super) const SERVER: &str = "server";
/// The keys `server` requires when it is written, in byte order (CFG-1.9, rule 1).
pub(super) const REQUIRED: [&str; 3] = ["address", "tls_certificate", "tls_key"];
/// The listening address when `server.listen` is left out (CFG-2.10).
const DEFAULT_LISTEN: &str = "127.0.0.1:8443";
/// The most trusted proxies (CFG-2.3).
const MOST_TRUSTED_PROXIES: u32 = 32;
/// The host of a local address that is a name (CFG-1.9, rule 4).
const LOCAL_NAME: &str = "localhost";
/// What a finding of rule 4 of CFG-1.9 accepts.
const LOCAL_ACCEPTED: [&str; 3] = [LOCAL_NAME, "127.0.0.1", "::1"];

/// The key `key` of `server`.
fn server(key: &'static str) -> KeyPath {
    KeyPath::known(SERVER, key)
}

/// The keys of `server` (CFG-2.1 to CFG-2.4, CFG-2.10 to CFG-2.13). `server.name` has no
/// default in the file: it takes the feed identity of the start (CFG-2.15,
/// [`Configuration::name_server`]).
pub(super) fn server_keys() -> Vec<KeySpec> {
    let of = Duration::whole;
    let off = || KeyDefault::Constant(Value::Boolean(false));
    vec![
        spec(server("address"), ValueKind::Address, KeyDefault::Required),
        spec(
            server("name"),
            ValueKind::Text { least: 1, most: 64 },
            KeyDefault::Optional,
        ),
        spec(
            server("trusted_proxies"),
            ValueKind::List {
                item: Box::new(ValueKind::Network),
                least: 0,
                most: MOST_TRUSTED_PROXIES,
            },
            KeyDefault::Constant(Value::List(Vec::new())),
        ),
        spec(
            server("drain"),
            ValueKind::Duration {
                least: of(5, DurationUnit::Seconds),
                most: of(300, DurationUnit::Seconds),
            },
            KeyDefault::Constant(Value::Duration(of(30, DurationUnit::Seconds))),
        ),
        spec(
            server("listen"),
            ValueKind::ListeningAddress,
            KeyDefault::Constant(Value::Text(DEFAULT_LISTEN.to_owned())),
        ),
        spec(
            server("tls_certificate"),
            ValueKind::Secret,
            KeyDefault::Required,
        ),
        spec(server("tls_key"), ValueKind::Secret, KeyDefault::Required),
        spec(server("tls_1_2"), ValueKind::Boolean, off()),
        spec(server("development"), ValueKind::Boolean, off()),
    ]
}

/// Rule 3 of CFG-1.9: outside development mode, `server.address` is `https`.
pub(super) fn address_is_https_outside_development(configuration: &Configuration) -> Vec<Finding> {
    let path = server("address");
    match configuration.address(&path) {
        Some(address) if !is_development(configuration) && !address.starts_with("https://") => {
            vec![Finding::invalid(&path, vec!["https".to_owned()])]
        }
        _ => Vec::new(),
    }
}

/// Rule 4 of CFG-1.9 up to 0.3.0: in development mode, the host of `server.address` is local
/// ([`development_address_is_local`]), and `server.listen` is an address of `127.0.0.0/8` or
/// `::1`; a finding at each key that is not.
pub(super) fn development_is_local(configuration: &Configuration) -> Vec<Finding> {
    let mut findings = development_address_is_local(configuration);
    let listen = server("listen");
    let listen_is_local = configuration
        .text(&listen)
        .and_then(listening_address)
        .is_none_or(|(host, _)| is_loopback(host));
    if is_development(configuration) && !listen_is_local {
        findings.push(not_local(&listen));
    }
    findings
}

/// The part of rule 4 of CFG-1.9 about `server.address`: in development mode, its host is
/// `localhost`, an address of `127.0.0.0/8` or `::1`.
pub(super) fn development_address_is_local(configuration: &Configuration) -> Vec<Finding> {
    let address = server("address");
    let is_local = configuration.address(&address).is_none_or(|text| {
        let host = address_host(text);
        host == LOCAL_NAME || host.parse::<IpAddr>().is_ok_and(is_loopback)
    });
    if is_development(configuration) && !is_local {
        vec![not_local(&address)]
    } else {
        Vec::new()
    }
}

/// The finding at `path`, a key that development mode wants on this machine (CFG-1.9, rule 4).
pub(super) fn not_local(path: &KeyPath) -> Finding {
    Finding::invalid(path, LOCAL_ACCEPTED.map(str::to_owned).to_vec())
}

/// Whether `server.development` is true.
pub(super) fn is_development(configuration: &Configuration) -> bool {
    configuration.boolean(&server("development")) == Some(true)
}

impl Configuration {
    /// Gives `server.name`, when the file leaves it out, the feed identity of this start: the
    /// 36 characters of `feed_identity` (CFG-2.15, STO-5.1). A name the file writes is kept.
    ///
    /// ```
    /// use ceyx_configuration::{KeyPath, Registry, read};
    /// use uuid::Uuid;
    ///
    /// let file = "[storage]\nendpoint = 'https://s3.example.com'\nbucket = 'ceyx'\n";
    /// let mut configuration = read(file, &Registry::installation()).unwrap();
    /// configuration.name_server(Uuid::nil());
    /// let name = KeyPath::parse("server.name").unwrap();
    /// assert_eq!(configuration.text(&name), Some("00000000-0000-0000-0000-000000000000"));
    /// ```
    pub fn name_server(&mut self, feed_identity: Uuid) {
        let path = server("name");
        if self.value(&path).is_none() {
            self.set(path, Value::Text(feed_identity.hyphenated().to_string()));
        }
    }
}
