//! An invented certificate authority, a certificate of `localhost` it signed and its key: test
//! data of the certificates that are trusted or not (TST-1.5, REL-3.3).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{
    KeyDefault, KeyPath, KeySpec, Registry, SecretSource, TrustedAuthorities, ValueKind, read,
    read_trusted_authorities,
};
use ceyx_http_client::HttpClient;

use crate::AccipiterClient;

/// The certificate of the invented authority.
const AUTHORITY: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIBqzCCAVGgAwIBAgIUebmxUebFLEx/BNXaLE8jpVbA/3owCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjIzMDIz\n\
MzU2WhgPMjEyNjExMjkwMjMzNTZaMCIxIDAeBgNVBAMMF0ludmVudGVkIHRlc3Qg\n\
YXV0aG9yaXR5MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEIiudcGbvCUol7mX1\n\
KxqVWxkHYt5NchwBtonykByFred3ctkMCxXJ5S5UPBeXMgx3aW3jS4GuiUJs1Yfe\n\
UWp5u6NjMGEwHQYDVR0OBBYEFNvRFysmeFQNGK6zPnplDFHQGDqaMB8GA1UdIwQY\n\
MBaAFNvRFysmeFQNGK6zPnplDFHQGDqaMA8GA1UdEwEB/wQFMAMBAf8wDgYDVR0P\n\
AQH/BAQDAgIEMAoGCCqGSM49BAMCA0gAMEUCIQCUa3ij7IQEeVcHJxdFCNaSmlx6\n\
13DggcRFDhQjovPkBQIgd8BgVgwrX8aPyUeeylxpLKVs/eqkqPuGz4wYI3gG/uc=\n\
-----END CERTIFICATE-----\n";

/// The certificate of `localhost` and `127.0.0.1`, signed by the authority.
const CERTIFICATE: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIByTCCAXCgAwIBAgIUF1Fcjelj0OZOYr4Kk3tQ5gOgntcwCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjIzMDIz\n\
MzU2WhgPMjEyNjExMjkwMjMzNTZaMBQxEjAQBgNVBAMMCWxvY2FsaG9zdDBZMBMG\n\
ByqGSM49AgEGCCqGSM49AwEHA0IABFlwNQUZoSJ5kYrs23bWxOx5r9uzx+QyMVic\n\
mjRRoDHzcQjEgZTtsmU8xknknokk4y0Sc1z+8+GzEFxxcn8FqiajgY8wgYwwGgYD\n\
VR0RBBMwEYIJbG9jYWxob3N0hwR/AAABMAkGA1UdEwQCMAAwEwYDVR0lBAwwCgYI\n\
KwYBBQUHAwEwDgYDVR0PAQH/BAQDAgeAMB0GA1UdDgQWBBQ37MMN+6B+GWmKGnRK\n\
YJ2t9Z/x4DAfBgNVHSMEGDAWgBTb0RcrJnhUDRiusz56ZQxR0Bg6mjAKBggqhkjO\n\
PQQDAgNHADBEAiBdhubrPlpaTDBAcUwkTOcQQr8uAVr8hZZqd7Oe34tZCAIgYxYT\n\
3CG9HmtdiuWIXkF2MAFsP5hEloIoZ/EKpwc0hhg=\n\
-----END CERTIFICATE-----\n";

/// The key of [`CERTIFICATE`].
const KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg8SG2GYZ506EhzBqE\n\
RTs++czd7wqRZHlHPJlSdXoPkYKhRANCAARZcDUFGaEieZGK7Nt21sTsea/bs8fk\n\
MjFYnJo0UaAx83EIxIGU7bJlPMZJ5J6JJOMtEnNc/vPhsxBccXJ/Baom\n\
-----END PRIVATE KEY-----\n";

/// The certificate and the key as files, which are removed with it.
pub(super) struct Files(PathBuf);

impl Files {
    /// Writes them in a folder of their own, of the test `name`.
    pub(super) fn write(name: &str) -> Self {
        let folder = format!("ceyx-accipiter-client-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("certificate.pem"), CERTIFICATE).unwrap();
        std::fs::write(folder.join("key.pem"), KEY).unwrap();
        Self(folder)
    }

    /// The arguments with which the laboratory serves HTTPS with them.
    pub(super) fn arguments(&self) -> [String; 4] {
        let path = |name: &str| self.0.join(name).to_str().unwrap().to_owned();
        [
            "--certificate".to_owned(),
            path("certificate.pem"),
            "--key".to_owned(),
            path("key.pem"),
        ]
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The file of authorities of the tests.
struct AuthorityFile;

impl SecretSource for AuthorityFile {
    fn read_file(&self, _path: &Path) -> Option<Vec<u8>> {
        Some(AUTHORITY.as_bytes().to_vec())
    }

    fn read_variable(&self, _name: &str) -> Option<String> {
        None
    }
}

/// The authorities of a configuration that trusts [`AUTHORITY`].
fn authorities() -> TrustedAuthorities {
    let key = KeySpec {
        path: KeyPath::parse("server.trusted_authorities").unwrap(),
        kind: ValueKind::Path,
        default: KeyDefault::Optional,
    };
    let registry = Registry::new(vec![key], Vec::new()).unwrap();
    let path = if cfg!(windows) {
        "C:\\ca.pem"
    } else {
        "/ca.pem"
    };
    let text = format!("[server]\ntrusted_authorities = '{path}'\n");
    read_trusted_authorities(&read(&text, &registry).unwrap(), &AuthorityFile).unwrap()
}

/// The client of the Accipiter at `address` that trusts [`AUTHORITY`].
pub(super) fn trusting_client(address: &str) -> AccipiterClient {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let port = Arc::<ManualClock>::clone(&clock);
    let http = HttpClient::trusting(port, &authorities()).unwrap();
    let randomness = Arc::new(ScriptedRandomness::new(Vec::new()));
    AccipiterClient::new(address, http, clock, randomness)
}
