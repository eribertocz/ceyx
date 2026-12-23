//! The tests of sign-out and back-channel sign-out (SGN-7.1, SGN-7.2, CON-45.6, CON-45.7,
//! CON-45.8), with a store in memory, one file per part: the address and answer of the
//! provider's sign-out, signing out, the logout token, and the back-channel sign-out.

mod address;
mod back_channel;
mod ending;
mod logout_token;
mod signing_out;
mod store;
mod tokens;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind, Uuid};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_http_server::{CookieName, RequestHead, SetCookie};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::session::{HeldSessions, SealedSteps, SessionKeys};

use super::{BackChannel, SeenLogoutTokens};
use crate::attempt::{ExchangedTokens, SecretText};
use crate::id_token::{
    ExpectedNonce, IdTokenExpectations, LogoutTokenExpectations, person_at_sign_in,
    validate_id_token,
};
use crate::session::{CreatedSession, NewSession, SessionLimits, Sessions};
use store::MemoryStore;
use tokens::{KEY_X, NOW_SECONDS};

/// The invented issuer of the tokens.
const ISSUER: &str = "https://login.example.invalid/tenant";

/// The invented client identifier of Ceyx.
const CLIENT_ID: &str = "ceyx-web";

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// An invented ID token of the person of the logout tokens, with the `sid`
/// `provider-session-1`, valid at [`NOW_SECONDS`].
const ID_TOKEN: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6WyJjZXl4LXdl\
YiIsImFub3RoZXItY2xpZW50Il0sImF6cCI6ImNleXgtd2ViIiwiZXhwIjoxODAwMDAwMzAwLCJpYXQiOjE3OTk5\
OTk5OTAsIm5iZiI6MTc5OTk5OTk5MCwibm9uY2UiOiJub25jZS1vZi10aGUtYXR0ZW1wdCIsIm5hbWUiOiJBZGEg\
RXhhbXBsZSIsImVtYWlsIjoiYWRhQGV4YW1wbGUuaW52YWxpZCIsImdyb3VwcyI6WyJldmVyeW9uZSIsImJpLWF1\
dGhvcnMiXSwic2lkIjoicHJvdmlkZXItc2Vzc2lvbi0xIn0.daZYUYbA-DZl61_RyhWGM_GpNP3pkKYYJRFThPOE\
_sirqRKcdPQvg5QW9qp_KfV0FgaftsmqNVQuH1jFrC8NAQ";

/// The wall time `seconds` after the instant the tokens are made for.
fn after_now(seconds: i64) -> WallTime {
    WallTime::from_unix_nanoseconds(i128::from(NOW_SECONDS + seconds) * NANOSECONDS_PER_SECOND)
}

/// The keys of the issuer: the key that signed the tokens, as `key-1`.
fn issuer_keys() -> JsonWebKeySet {
    let set =
        format!(r#"{{"keys":[{{"kty":"OKP","crv":"Ed25519","kid":"key-1","x":"{KEY_X}"}}]}}"#);
    JsonWebKeySet::read(set.as_bytes()).unwrap()
}

/// What the logout tokens are checked against at `now`, with `keys`.
fn logout_expectations(keys: &JsonWebKeySet, now: WallTime) -> LogoutTokenExpectations<'_> {
    LogoutTokenExpectations {
        issuer: ISSUER,
        client_id: CLIENT_ID,
        algorithms: &[SignatureAlgorithm::EdDsa],
        keys,
        now,
    }
}

/// The secret text of `token`.
fn secret(token: &str) -> SecretText {
    SecretText::new(token.to_owned())
}

/// One server of the tests: its store, keys, ports, index and the logout tokens it saw.
struct Setup {
    /// The store.
    store: MemoryStore,
    /// The keys of `keys.sessions`.
    keys: SessionKeys,
    /// The clock.
    clock: ManualClock,
    /// The randomness of the server.
    randomness: ScriptedRandomness,
    /// The index of the server.
    index: SessionIndex,
    /// The keys of the issuer.
    issuer_keys: JsonWebKeySet,
    /// The logout tokens the server saw.
    seen: SeenLogoutTokens,
}

impl Setup {
    /// A server with an empty store.
    fn new() -> Self {
        Self {
            store: MemoryStore::default(),
            keys: SessionKeys::from_configured(&[KEY.as_bytes()]).unwrap(),
            clock: ManualClock::new(after_now(0)),
            randomness: ScriptedRandomness::new(
                (0..200_000_u32)
                    .map(|index| u8::try_from((index * 7 + index / 251 + 13) % 251).unwrap())
                    .collect(),
            ),
            index: SessionIndex::new(),
            issuer_keys: issuer_keys(),
            seen: SeenLogoutTokens::new(),
        }
    }

    /// The sessions of the server.
    fn sessions(&self) -> Sessions<'_> {
        Sessions {
            steps: SealedSteps {
                store: &self.store,
                keys: &self.keys,
                clock: &self.clock,
                randomness: &self.randomness,
                server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
            },
            index: &self.index,
            limits: SessionLimits {
                idle: std::time::Duration::from_hours(2),
                longest: std::time::Duration::from_hours(12),
                screen_longest: None,
            },
            issuers: crate::session::tests::issuers(),
        }
    }

    /// The back-channel sign-out of the server, now.
    fn back_channel(&self) -> BackChannel<'_> {
        BackChannel {
            sessions: self.sessions(),
            seen: &self.seen,
            expectations: logout_expectations(&self.issuer_keys, after_now(0)),
        }
    }

    /// The feed of the server, started.
    async fn feed(&self) -> FeedWriter<'_> {
        FeedWriter::start(
            &self.store,
            &self.clock,
            &self.randomness,
            Version::parse("0.2.0").unwrap(),
        )
        .await
        .unwrap()
    }

    /// Creates a session of the person of the ID token, `sid` `provider-session-1`.
    async fn create(&self, feed: &mut FeedWriter<'_>, memory: &mut HeldSessions) -> CreatedSession {
        self.sessions()
            .create(feed, memory, new_session())
            .await
            .unwrap()
    }
}

/// The grants of a valid configuration of 0.2.0 that makes `everyone` readers.
fn grants() -> RoleGrants {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx-web\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [roles]\nreaders = [\"everyone\"]\n"
    );
    RoleGrants::from_configuration(&read(&text, &Registry::installation_0_2_0()).unwrap())
}

/// A session of the person of the ID token.
fn new_session() -> NewSession {
    let keys = issuer_keys();
    let nonce = secret("nonce-of-the-attempt");
    let expectations = IdTokenExpectations {
        issuer: ISSUER,
        client_id: CLIENT_ID,
        algorithms: &[SignatureAlgorithm::EdDsa],
        keys: &keys,
        nonce: ExpectedNonce::OfAttempt(&nonce),
        now: after_now(0),
    };
    let token = validate_id_token(&secret(ID_TOKEN), &expectations).unwrap();
    let person = person_at_sign_in(&token, token.groups("groups"), &grants()).unwrap();
    let tokens = ExchangedTokens {
        id_token: secret(ID_TOKEN),
        access_token: secret("access-token-of-the-sign-in-0001"),
        refresh_token: None,
        expires_in: Some(300),
    };
    NewSession::at_sign_in(
        &person,
        &token,
        tokens,
        SessionsSessionKind::Person,
        SessionsSessionDevice::Computer,
    )
}

/// A `POST /signout` of the server's own site with the cookie of `created`.
fn sign_out_request(created: &CreatedSession) -> RequestHead {
    let SetCookie::Set(CookieName::Session, value) = &created.cookie else {
        panic!("the session cookie is set");
    };
    let digits = value
        .bits()
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"));
    RequestHead {
        method: "POST".to_owned(),
        target: "/signout".to_owned(),
        headers: vec![
            (
                "Cookie".to_owned(),
                format!("{}={digits}", CookieName::Session.as_str()).into_bytes(),
            ),
            ("Origin".to_owned(), b"https://ceyx.example.com".to_vec()),
        ],
    }
}
