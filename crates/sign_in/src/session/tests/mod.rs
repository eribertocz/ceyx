//! The tests of the sessions (SGN-1.6, SGN-4.1, SGN-4.2, SGN-4.3, SGN-4.5, SGN-4.8, SGN-4.9,
//! SGN-4.10, SGN-4.15), with a store in memory that counts its requests, one file per part: the
//! device kind, creation and what is kept, the checks of every request, use, the end by time
//! and the end.

mod contested;
mod create;
mod device;
mod end;
mod issuers;
mod lifetime;
mod openings;
mod record;
mod request;
mod usage;

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind, Uuid};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_http_server::{CookieName, RequestHead, SetCookie};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::session::{HeldSessions, SealedSteps, SessionKeys};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::{ConfiguredIssuers, CreatedSession, NewSession, SessionLimits, Sessions};
use crate::attempt::{ExchangedTokens, SecretText};
use crate::id_token::{ExpectedNonce, IdTokenExpectations, person_at_sign_in, validate_id_token};

/// The instant the token below is made for, in seconds.
const NOW_SECONDS: i64 = 1_800_000_000;

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The `x` of the public key that signed the token (RFC 8037, appendix A.1).
const KEY_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// An invented ID token that passes the nine checks at [`NOW_SECONDS`]: issuer
/// `https://login.example.invalid/tenant`, `sub` `a1b2c3d4-person-0002`, groups `everyone` and
/// `bi-authors`, `sid` `provider-session-1`.
const TOKEN: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6WyJjZXl4LXdl\
YiIsImFub3RoZXItY2xpZW50Il0sImF6cCI6ImNleXgtd2ViIiwiZXhwIjoxODAwMDAwMzAwLCJpYXQiOjE3OTk5\
OTk5OTAsIm5iZiI6MTc5OTk5OTk5MCwibm9uY2UiOiJub25jZS1vZi10aGUtYXR0ZW1wdCIsIm5hbWUiOiJBZGEg\
RXhhbXBsZSIsImVtYWlsIjoiYWRhQGV4YW1wbGUuaW52YWxpZCIsImdyb3VwcyI6WyJldmVyeW9uZSIsImJpLWF1\
dGhvcnMiXSwic2lkIjoicHJvdmlkZXItc2Vzc2lvbi0xIn0.daZYUYbA-DZl61_RyhWGM_GpNP3pkKYYJRFThPOE\
_sirqRKcdPQvg5QW9qp_KfV0FgaftsmqNVQuH1jFrC8NAQ";

/// The ID token [`TOKEN`] without `sid`.
const TOKEN_WITHOUT_SID: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6WyJjZXl4LXdl\
YiIsImFub3RoZXItY2xpZW50Il0sImF6cCI6ImNleXgtd2ViIiwiZXhwIjoxODAwMDAwMzAwLCJpYXQiOjE3OTk5\
OTk5OTAsIm5iZiI6MTc5OTk5OTk5MCwibm9uY2UiOiJub25jZS1vZi10aGUtYXR0ZW1wdCIsIm5hbWUiOiJBZGEg\
RXhhbXBsZSIsImVtYWlsIjoiYWRhQGV4YW1wbGUuaW52YWxpZCIsImdyb3VwcyI6WyJldmVyeW9uZSIsImJpLWF1\
dGhvcnMiXX0.K990zbTHtRl5fggD-T90x75LGPwvC0_pSC4bw42WY0d0GIZqEV32llXmIXwfmQmX2xP8uEIpkgDJ\
VG-89X0oBg";

/// The issuer of the token.
const ISSUER: &str = "https://login.example.invalid/tenant";

/// The invented access token of the sign-in.
const ACCESS_TOKEN: &str = "access-token-of-the-sign-in-0001";

/// The invented refresh token of the sign-in.
const REFRESH_TOKEN: &str = "refresh-token-of-the-sign-in-0001";

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// Another key: the bytes 0x40 to 0x5f.
const OTHER_KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";

/// The origin of the invented server.
const OWN_ORIGIN: &str = "https://ceyx.example.test";

/// What the store in memory holds and counts.
#[derive(Default)]
struct State {
    /// The objects, by name.
    objects: BTreeMap<String, Vec<u8>>,
    /// The objects another server creates just before this store is asked to create one of
    /// the same name.
    taken: BTreeMap<String, Vec<u8>>,
    /// The requests made, of any kind.
    requests: usize,
    /// Whether every create is refused, as in read-only mode (ADM-6.6).
    read_only: bool,
}

/// A store in memory, which counts its requests.
#[derive(Default)]
pub(super) struct MemoryStore(Mutex<State>);

impl MemoryStore {
    /// The requests made since the last call.
    pub(super) fn take_requests(&self) -> usize {
        std::mem::take(&mut self.0.lock().unwrap().requests)
    }

    /// Refuses every create from now on, or none, as the read-only mode does (ADM-6.6).
    pub(super) fn read_only(&self, read_only: bool) {
        self.0.lock().unwrap().read_only = read_only;
    }

    /// Every object, by name.
    pub(super) fn objects(&self) -> BTreeMap<String, Vec<u8>> {
        self.0.lock().unwrap().objects.clone()
    }

    /// Puts `bytes` as the object `name`.
    pub(super) fn put(&self, name: &str, bytes: Vec<u8>) {
        let mut state = self.0.lock().unwrap();
        state.objects.insert(name.to_owned(), bytes);
    }

    /// Removes the object `name` and answers its bytes.
    pub(super) fn take(&self, name: &str) -> Vec<u8> {
        self.0.lock().unwrap().objects.remove(name).unwrap()
    }

    /// Lets another server create the object `name` with `bytes` first: a create of that name
    /// stores it and answers that it exists.
    pub(super) fn taken_first(&self, name: &str, bytes: Vec<u8>) {
        self.0.lock().unwrap().taken.insert(name.to_owned(), bytes);
    }
}

impl ObjectStore for MemoryStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            if state.read_only {
                return Err(read_only_refusal());
            }
            state.requests += 1;
            if let Some(taken) = state.taken.remove(name.as_str()) {
                state.objects.insert(name.as_str().to_owned(), taken);
            }
            if state.objects.contains_key(name.as_str()) {
                return Ok(CreateOutcome::Exists);
            }
            state.objects.insert(name.as_str().to_owned(), body);
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.requests += 1;
            Ok(state
                .objects
                .get(name.as_str())
                .cloned()
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            let mut state = self.0.lock().unwrap();
            state.requests += 1;
            Ok(state
                .objects
                .keys()
                .filter(|name| name.starts_with(prefix))
                .map(|name| ObjectName::new(name).unwrap())
                .collect())
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.0.lock().unwrap().objects.remove(name.as_str());
            Ok(())
        })
    }
}

/// `CYX_STO_READ_ONLY`, as the guarded store answers it.
pub(crate) fn read_only_refusal() -> Failure {
    let wait = RetryAfterSeconds::new(60).unwrap();
    Failure::retry_after(RetryAfterErrorCode::STO_READ_ONLY, wait)
}

/// Randomness of `seed`.
pub(super) fn randomness(seed: u32) -> ScriptedRandomness {
    ScriptedRandomness::new(
        (0..200_000_u32)
            .map(|index| u8::try_from((index * 7 + index / 251 + seed * 13) % 251).unwrap())
            .collect(),
    )
}

/// The keys of `keys.sessions` holding `key`.
pub(super) fn keys(key: &str) -> SessionKeys {
    SessionKeys::from_configured(&[key.as_bytes()]).unwrap()
}

/// The other key of the tests.
pub(super) fn other_keys() -> SessionKeys {
    keys(OTHER_KEY)
}

/// One server of the tests: its store, keys, ports and index.
pub(super) struct Setup {
    /// The store, shared with the other servers of a test.
    pub(super) store: MemoryStore,
    /// The keys of `keys.sessions`.
    pub(super) keys: SessionKeys,
    /// The clock.
    pub(super) clock: ManualClock,
    /// The randomness of the server.
    pub(super) randomness: ScriptedRandomness,
    /// The index of the server.
    pub(super) index: SessionIndex,
}

/// The issuers configured: that of the tokens of the tests.
pub(crate) fn issuers() -> &'static ConfiguredIssuers {
    Box::leak(Box::new(ConfiguredIssuers::new([ISSUER.to_owned()])))
}

impl Setup {
    /// A server with an empty store and the randomness of `seed`.
    pub(super) fn new(seed: u32) -> Self {
        Self {
            store: MemoryStore::default(),
            keys: keys(KEY),
            clock: ManualClock::new(after_now(0)),
            randomness: randomness(seed),
            index: SessionIndex::new(),
        }
    }

    /// The sealed steps of the server, over `store` with `keys`.
    pub(super) fn steps_on<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        keys: &'a SessionKeys,
    ) -> SealedSteps<'a> {
        SealedSteps {
            store,
            keys,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        }
    }

    /// The sessions of the server.
    pub(super) fn sessions(&self) -> Sessions<'_> {
        self.sessions_on(&self.store)
    }

    /// The sessions of the server over `store`.
    pub(super) fn sessions_on<'a>(&'a self, store: &'a dyn ObjectStore) -> Sessions<'a> {
        Sessions {
            steps: self.steps_on(store, &self.keys),
            index: &self.index,
            limits: limits(),
            issuers: issuers(),
        }
    }

    /// The feed of the server over `store`, started.
    pub(super) async fn feed_on<'a>(&'a self, store: &'a dyn ObjectStore) -> FeedWriter<'a> {
        FeedWriter::start(
            store,
            &self.clock,
            &self.randomness,
            Version::parse("0.2.0").unwrap(),
        )
        .await
        .unwrap()
    }

    /// Creates a session of the person of the token with `feed`, held in `memory`.
    pub(super) async fn create(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
    ) -> CreatedSession {
        self.sessions()
            .create(feed, memory, new_session(SessionsSessionDevice::Phone))
            .await
            .unwrap()
    }
}

/// The times a session of the tests lives: idle 2 hours, longest 12 hours, and no longest life
/// of a `screen` session.
pub(super) const fn limits() -> SessionLimits {
    SessionLimits {
        idle: Duration::from_hours(2),
        longest: Duration::from_hours(12),
        screen_longest: None,
    }
}

/// The wall time `seconds` after the instant the token is made for.
pub(super) fn after_now(seconds: i64) -> WallTime {
    WallTime::from_unix_nanoseconds(i128::from(NOW_SECONDS + seconds) * NANOSECONDS_PER_SECOND)
}

/// The grants of a valid configuration of 0.2.0 that makes `bi-authors` authors.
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
         [roles]\nauthors = [\"bi-authors\"]\nreaders = [\"everyone\"]\n"
    );
    RoleGrants::from_configuration(&read(&text, &Registry::installation_0_2_0()).unwrap())
}

/// The session of the person of the token on a device of `device`, with the tokens of its
/// sign-in.
pub(super) fn new_session(device: SessionsSessionDevice) -> NewSession {
    new_session_of(device, TOKEN)
}

/// The `screen` session of the person of the token on a device of `device` (SGN-4.9).
pub(super) fn new_screen_session(device: SessionsSessionDevice) -> NewSession {
    new_session_of_kind(device, TOKEN, SessionsSessionKind::Screen)
}

/// The session of the person of the ID token `id_token` on a device of `device`, with the
/// tokens of its sign-in.
pub(super) fn new_session_of(device: SessionsSessionDevice, id_token: &str) -> NewSession {
    new_session_of_kind(device, id_token, SessionsSessionKind::Person)
}

/// The session of kind `kind` of the person of the ID token `id_token` on a device of `device`,
/// with the tokens of its sign-in.
pub(super) fn new_session_of_kind(
    device: SessionsSessionDevice,
    id_token: &str,
    kind: SessionsSessionKind,
) -> NewSession {
    let set =
        format!(r#"{{"keys":[{{"kty":"OKP","crv":"Ed25519","kid":"key-1","x":"{KEY_X}"}}]}}"#);
    let keys = JsonWebKeySet::read(set.as_bytes()).unwrap();
    let nonce = SecretText::new("nonce-of-the-attempt".to_owned());
    let expectations = IdTokenExpectations {
        issuer: ISSUER,
        client_id: "ceyx-web",
        algorithms: &[SignatureAlgorithm::EdDsa],
        keys: &keys,
        nonce: ExpectedNonce::OfAttempt(&nonce),
        now: after_now(0),
    };
    let token = validate_id_token(&SecretText::new(id_token.to_owned()), &expectations).unwrap();
    let person = person_at_sign_in(&token, token.groups("groups"), &grants()).unwrap();
    let tokens = ExchangedTokens {
        id_token: SecretText::new(id_token.to_owned()),
        access_token: SecretText::new(ACCESS_TOKEN.to_owned()),
        refresh_token: Some(SecretText::new(REFRESH_TOKEN.to_owned())),
        expires_in: Some(300),
    };
    NewSession::at_sign_in(&person, &token, tokens, kind, device)
}

/// The text of the cookie a session was created with: its 64 lowercase hexadecimal digits.
pub(super) fn cookie_of(created: &CreatedSession) -> String {
    let SetCookie::Set(CookieName::Session, value) = &created.cookie else {
        panic!("the session cookie is set");
    };
    value
        .bits()
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"))
}

/// A request to `target` from the server's own site, with the header lines `headers`.
pub(super) fn request(target: &str, headers: &[(&str, &str)]) -> RequestHead {
    let mut lines = vec![
        ("Ceyx-Request".to_owned(), b"act".to_vec()),
        ("Origin".to_owned(), OWN_ORIGIN.as_bytes().to_vec()),
        ("Sec-Fetch-Site".to_owned(), b"same-origin".to_vec()),
    ];
    for (name, value) in headers {
        lines.retain(|(present, _)| !present.eq_ignore_ascii_case(name));
        lines.push(((*name).to_owned(), value.as_bytes().to_vec()));
    }
    RequestHead {
        method: "GET".to_owned(),
        target: target.to_owned(),
        headers: lines,
    }
}

/// A request from the server's own site with the session cookie `cookie`, marked `mark`.
pub(super) fn with_cookie(cookie: &str, mark: &str) -> RequestHead {
    let value = format!("{}={cookie}", CookieName::Session.as_str());
    request(
        "/api/v1/sessions",
        &[("Cookie", &value), ("Ceyx-Request", mark)],
    )
}

/// The origin of the invented server.
pub(super) const fn own_origin() -> &'static str {
    OWN_ORIGIN
}

/// The access token of the sign-in.
pub(super) const fn access_token() -> &'static str {
    ACCESS_TOKEN
}
