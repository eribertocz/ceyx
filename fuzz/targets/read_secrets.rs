//! `read_secrets` of Configuration: the PEM and DER readers of the TLS certificate, the TLS
//! key and the client key (CFG-2.14, CFG-3.25). The input is the bytes of every secret file.
#![no_main]

use std::path::Path;

use ceyx_configuration::{Registry, SecretSource, read, read_secrets};
use libfuzzer_sys::fuzz_target;

/// A configuration of 0.2.0 whose three secrets with a form are files, and whose other
/// secrets are variables.
const CONFIGURATION: &str = r#"
[storage]
folder = "/srv/ceyx"

[server]
address = "https://ceyx.example.com"
tls_certificate = { file = "/run/ceyx/certificate.pem" }
tls_key = { file = "/run/ceyx/key.pem" }

[identity]
issuer = "https://id.example.com"
client_id = "ceyx"
client_key = { file = "/run/ceyx/client.pem" }

[keys]
sessions = [{ env = "CEYX_SESSION_KEY" }]

[accipiter]
resource = "https://accipiter.example.com"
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
    if let Ok(configuration) = read(CONFIGURATION, &Registry::installation_0_2_0()) {
        let _ = read_secrets(&configuration, &InputSource(input));
    }
});
