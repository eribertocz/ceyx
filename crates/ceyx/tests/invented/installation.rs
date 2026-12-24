//! An invented installation for the tests that run the built executable: its secrets and its
//! configuration (TST-1.5).

use std::path::Path;
use std::process::Command;

/// An invented certificate of `ceyx.example`, signed by an invented authority: test data of
/// the secrets of the table `server` (TST-1.5).
const CERTIFICATE: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIByjCCAXCgAwIBAgIUIL6+jgoaVodMMryZlvGUgnl/olIwCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjEzMTg1\n\
MzM2WhgPMjEyNjExMTkxODUzMzZaMBcxFTATBgNVBAMMDGNleXguZXhhbXBsZTBZ\n\
MBMGByqGSM49AgEGCCqGSM49AwEHA0IABGlY3G+odW+EWESdZMNbUaqaKS/54Kub\n\
JMZjQiUAHm9shp1NtrfyJh3LOiNxqcKfB9+GLw6xZK2VicjlR6KGcK6jgYwwgYkw\n\
FwYDVR0RBBAwDoIMY2V5eC5leGFtcGxlMAkGA1UdEwQCMAAwEwYDVR0lBAwwCgYI\n\
KwYBBQUHAwEwDgYDVR0PAQH/BAQDAgeAMB0GA1UdDgQWBBTmTWy5nOmYGdcRQ8PC\n\
MNzfHPn7ODAfBgNVHSMEGDAWgBTEJwQdhqFMYkryMAeIwKO85Fj9WTAKBggqhkjO\n\
PQQDAgNIADBFAiAKGc8BsGIcCOEt+bJuGYGy90MT6gUk/OoyVqYqU1JtawIhAP/l\n\
BlpJ6fJTb2Xw6dJtp9Gs4jclc9Ojghgq0hqD948t\n\
-----END CERTIFICATE-----\n";

/// The invented key of [`CERTIFICATE`].
const KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg3KS3Vop/TfReVZ5y\n\
WTnj/R1P0K7g+FhsCizQsZUf/YChRANCAARpWNxvqHVvhFhEnWTDW1Gqmikv+eCr\n\
myTGY0IlAB5vbIadTba38iYdyzojcanCnwffhi8OsWStlYnI5UeihnCu\n\
-----END PRIVATE KEY-----\n";

/// The invented key of `keys.sessions`: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The invented key of `keys.signing`: an Ed25519 key in PKCS #8, as PEM.
const SIGNING_KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
-----END PRIVATE KEY-----\n";

/// The configuration of 0.4.0 of the store folder `folder`, with the tables 0.4.0 requires and
/// their secrets in variables; its issuer is under `.invalid`, so that no provider answers.
pub(crate) fn configuration_of(folder: &Path) -> String {
    format!(
        "[storage]\nfolder = '{}'\n\n\
         [server]\naddress = \"https://ceyx.example\"\nlisten_port = 8443\n\
         tls_certificate = {{ env = \"TLS_CERTIFICATE\" }}\ntls_key = {{ env = \"TLS_KEY\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"https://issuer.invalid\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"SESSION_KEY\" }}]\n\
         signing = [{{ env = \"SIGNING_KEY\" }}]\n\n\
         [accipiter]\naddress = \"https://accipiter.example\"\n",
        folder.display()
    )
}

/// `command` with the secrets of [`configuration_of`] in its variables, and without `CEYX_CONFIG`.
pub(crate) fn with_secrets(command: &mut Command) -> &mut Command {
    command
        .env_remove("CEYX_CONFIG")
        .env("TLS_CERTIFICATE", CERTIFICATE)
        .env("TLS_KEY", KEY)
        .env("CLIENT_SECRET", "invented-secret")
        .env("SESSION_KEY", SESSION_KEY)
        .env("SIGNING_KEY", SIGNING_KEY)
}
