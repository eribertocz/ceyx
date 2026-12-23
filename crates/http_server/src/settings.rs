//! The settings of a server, read from the checked configuration (CFG-2.1 to CFG-2.14):
//! where it listens, its own origin, its TLS and the proxies it trusts (ADM-8.3).

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use ceyx_configuration::{Configuration, KeyPath, SecretValue, Secrets, Value};
use ceyx_contracts::error::Failure;
use tokio_rustls::rustls::ServerConfig;

use crate::client_address::TrustedProxies;
use crate::tls::{TlsVersions, tls_settings};

/// The table of the server (CFG-2).
const SERVER: &str = "server";

/// The port a browser leaves out of the origin of an `https` address.
const DEFAULT_HTTPS_PORT: &str = ":443";

/// The port a browser leaves out of the origin of an `http` address.
const DEFAULT_HTTP_PORT: &str = ":80";

/// What a server needs from the configuration.
#[derive(Clone, Debug)]
pub struct ServerSettings {
    /// The address and the port it listens on (`server.listen_address` and `server.listen_port`,
    /// REL-3.1).
    pub listen: SocketAddr,
    /// Its own origin, as a browser writes `Origin`: from `server.address` (CFG-2.1).
    pub own_origin: String,
    /// The proxies it trusts for the address of the client (`server.trusted_proxies`).
    pub trusted_proxies: TrustedProxies,
    /// Its TLS (CFG-2.11, CFG-2.12, CFG-2.14).
    pub(crate) tls: Arc<ServerConfig>,
}

impl ServerSettings {
    /// The settings of `configuration`, already checked, with its `secrets`, already read.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a key of the table `server` is missing or not in its form, or its
    /// certificate and key cannot make TLS settings: the configuration, its secrets and
    /// Crypto refuse each of these before a server is built (CFG-1.9, CFG-2.14).
    pub fn new(configuration: &Configuration, secrets: &Secrets) -> Result<Self, Failure> {
        let key = |name| KeyPath::from_parts(SERVER, name).ok_or_else(Failure::internal);
        let address: IpAddr = configuration
            .text(&key("listen_address")?)
            .and_then(|text| text.parse().ok())
            .ok_or_else(Failure::internal)?;
        let port = configuration
            .integer(&key("listen_port")?)
            .and_then(|port| u16::try_from(port).ok())
            .ok_or_else(Failure::internal)?;
        let own_origin = configuration
            .address(&key("address")?)
            .map(origin_of)
            .ok_or_else(Failure::internal)?;
        let networks = configuration
            .list(&key("trusted_proxies")?)
            .ok_or_else(Failure::internal)?;
        let trusted_proxies = TrustedProxies::new(networks.iter().map(|network| match network {
            Value::Text(text) => text.as_str(),
            _ => "",
        }))?;
        let versions = if configuration.boolean(&key("tls_1_2")?) == Some(true) {
            TlsVersions::Also1_2
        } else {
            TlsVersions::Only1_3
        };
        let secret = |name| {
            secrets
                .get(&key(name)?)
                .map(SecretValue::expose)
                .ok_or_else(Failure::internal)
        };
        let tls = tls_settings(secret("tls_certificate")?, secret("tls_key")?, versions)?;
        Ok(Self {
            listen: SocketAddr::new(address, port),
            own_origin,
            trusted_proxies,
            tls,
        })
    }
}

/// The origin of the address `address`: its scheme and its host in lower case, and its port
/// unless it is the default of its scheme; no path.
fn origin_of(address: &str) -> String {
    let (scheme, rest) = address.split_once("://").unwrap_or(("", address));
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let mut origin = format!("{scheme}://{authority}").to_ascii_lowercase();
    let default_port = if scheme.eq_ignore_ascii_case("https") {
        DEFAULT_HTTPS_PORT
    } else {
        DEFAULT_HTTP_PORT
    };
    if origin.ends_with(default_port) {
        origin.truncate(origin.len() - default_port.len());
    }
    origin
}
