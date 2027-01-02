//! The configuration of a server of the installation and the secrets it names, every value
//! invented (TST-1.5).

use super::{CLIENT_ID, HOST, ISSUER};

/// The certificate of the servers, which the invented authority signed.
const CERTIFICATE: &str = include_str!("invented/localhost.pem");

/// Its key.
const CERTIFICATE_KEY: &str = include_str!("invented/localhost-key.pem");

/// The key of `keys.sessions`: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The key of `keys.signing`: an Ed25519 key in PKCS #8, as PEM.
const SIGNING_KEY: &str = "-----BEGIN PRIVATE KEY-----\n\
                           MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
                           -----END PRIVATE KEY-----\n";

/// The secrets of [`text`], by the variables that hold them.
pub(crate) const SECRETS: [(&str, &str); 5] = [
    ("CEYX_TLS_CERTIFICATE", CERTIFICATE),
    ("CEYX_TLS_KEY", CERTIFICATE_KEY),
    ("CEYX_CLIENT_SECRET", "invented-client-secret"),
    ("CEYX_SESSION_KEY", SESSION_KEY),
    ("CEYX_SIGNING_KEY", SIGNING_KEY),
];

/// The group that makes a person an administrator.
pub(crate) const ADMINISTRATORS: &str = "admins";

/// The group that makes a person an author.
pub(crate) const AUTHORS: &str = "authors";

/// The group that makes a person a reader.
pub(crate) const READERS: &str = "staff";

/// The configuration of the server that listens on `port` with the table `storage` and grants
/// for `teams`. The limits of a person and of an address are raised: one program asks for
/// everybody.
pub(crate) fn text(storage: &str, port: u16, teams: &[String]) -> String {
    let teams: Vec<String> = teams
        .iter()
        .map(|team| format!("{{ group = \"{team}\", name = \"Invented {team}\" }}"))
        .collect();
    format!(
        "{storage}\n\
         [server]\naddress = \"https://{HOST}:{port}\"\nlisten_port = {port}\n\
         drain = \"5s\"\n\
         tls_certificate = {{ env = \"CEYX_TLS_CERTIFICATE\" }}\n\
         tls_key = {{ env = \"CEYX_TLS_KEY\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"{ISSUER}\"\nclient_id = \"{CLIENT_ID}\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
         signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
         [accipiter]\nresource = \"https://accipiter.example.invalid\"\n\n\
         [sign_in]\nstarts_per_address = 1000\n\n\
         [limits]\nrequests_per_minute = 10000\n\n\
         [roles]\nadministrators = [\"{ADMINISTRATORS}\"]\nauthors = [\"{AUTHORS}\"]\n\
         readers = [\"{READERS}\"]\nshareable_groups = [{}]\n",
        teams.join(", ")
    )
}
