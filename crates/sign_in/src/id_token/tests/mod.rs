//! The tests of the ID token, the person, the roles and the record at sign-in (SGN-1.2,
//! SGN-3.6 to SGN-3.17, SGN-3.20, ROL-8.4), one file per part.

mod claim_checks;
mod claim_times;
mod display;
mod display_tokens;
mod issuers;
mod memory_store;
mod person;
mod record;
mod renewal;
mod tokens;
mod unread_members;
mod validation;

use ceyx_clock_and_randomness::WallTime;
use ceyx_configuration::{Registry, read};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_roles::RoleGrants;

use super::{ExpectedNonce, IdTokenExpectations, ValidatedIdToken, validate_id_token};
use crate::attempt::SecretText;
use tokens::{KEY_X, NOW_SECONDS};

/// The invented issuer of the tokens.
const ISSUER: &str = "https://login.example.invalid/tenant";

/// The invented client identifier of Ceyx.
const CLIENT_ID: &str = "ceyx-web";

/// The `nonce` of the attempt of the tokens.
const NONCE: &str = "nonce-of-the-attempt";

/// The four algorithms of SGN-2.3.
const ALGORITHMS: [SignatureAlgorithm; 4] = [
    SignatureAlgorithm::Rs256,
    SignatureAlgorithm::Ps256,
    SignatureAlgorithm::Es256,
    SignatureAlgorithm::EdDsa,
];

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The wall time `seconds` and `nanoseconds` after the instant the tokens are made for.
fn after_now(seconds: i64, nanoseconds: i128) -> WallTime {
    WallTime::from_unix_nanoseconds(
        i128::from(NOW_SECONDS + seconds) * NANOSECONDS_PER_SECOND + nanoseconds,
    )
}

/// The keys of the issuer: the key that signed the tokens, as `key-1`.
fn issuer_keys() -> JsonWebKeySet {
    let set =
        format!(r#"{{"keys":[{{"kty":"OKP","crv":"Ed25519","kid":"key-1","x":"{KEY_X}"}}]}}"#);
    JsonWebKeySet::read(set.as_bytes()).expect("a key set")
}

/// What the tokens are checked against at `now`, with the keys `keys` and the attempt's
/// `nonce`.
fn expectations<'a>(
    keys: &'a JsonWebKeySet,
    nonce: &'a SecretText,
    now: WallTime,
) -> IdTokenExpectations<'a> {
    IdTokenExpectations {
        issuer: ISSUER,
        client_id: CLIENT_ID,
        algorithms: &ALGORITHMS,
        keys,
        nonce: ExpectedNonce::OfAttempt(nonce),
        now,
    }
}

/// The validated claims of `token`, now.
fn validated(token: &str) -> ValidatedIdToken {
    let keys = issuer_keys();
    let nonce = nonce();
    validate_id_token(
        &SecretText::new(token.to_owned()),
        &expectations(&keys, &nonce, after_now(0, 0)),
    )
    .expect("validated")
}

/// The `nonce` of the attempt.
fn nonce() -> SecretText {
    SecretText::new(NONCE.to_owned())
}

/// The absolute folder of storage, as a TOML literal string.
fn storage_folder() -> &'static str {
    if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    }
}

/// The grants of a valid configuration of 0.2.0 whose table `roles` holds `roles`.
fn grants(roles: &str) -> RoleGrants {
    let text = format!(
        "[storage]\nfolder = {}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx-web\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [roles]\n{roles}\n",
        storage_folder()
    );
    let configuration = read(&text, &Registry::installation_0_2_0()).expect("valid");
    RoleGrants::from_configuration(&configuration)
}
