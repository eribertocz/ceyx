//! `read_secrets` of Configuration: the PEM and DER readers of the TLS certificate, the TLS
//! key, the client key, the keys that sign and the trusted authorities (CFG-2.14, CFG-3.23,
//! CFG-3.25, REL-3.3, REL-3.6). The input is the bytes of every secret file.
#![no_main]

use std::path::Path;

use ceyx_configuration::{Registry, SecretSource, read, read_secrets};
use libfuzzer_sys::fuzz_target;

/// A configuration of 0.4.0 whose secrets with a form are files, but for the key of the
/// sessions, a variable.
const CONFIGURATION: &str = r#"
[storage]
folder = "/srv/ceyx"

[server]
address = "https://ceyx.example.com"
tls_certificate = { file = "/run/ceyx/certificate.pem" }
tls_key = { file = "/run/ceyx/key.pem" }
trusted_authorities = "/run/ceyx/authorities.pem"

[[identity.issuers]]
id = "people"
issuer = "https://id.example.com"
client_id = "ceyx"
client_key = { file = "/run/ceyx/client.pem" }

[keys]
sessions = { env = "CEYX_SESSION_KEY" }
signing = { file = "/run/ceyx/signing.key" }

[accipiter]
address = "https://accipiter.example.com"
"#;

/// The key of SGN-4.12 test case 46: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// Secrets whose every file holds the input.
struct InputSource<'a>(&'a [u8]);

impl SecretSource for InputSource<'_> {
    fn read_file(&self, _path: &Path) -> Option<Vec<u8>> {
        Some(self.0.to_vec())
    }

    fn read_variable(&self, _name: &str) -> Option<String> {
        Some(SESSION_KEY.to_owned())
    }
}

fuzz_target!(|input: &[u8]| {
    if let Ok(configuration) = read(CONFIGURATION, &Registry::installation_0_4_0()) {
        let _ = read_secrets(&configuration, &InputSource(input));
    }
});
