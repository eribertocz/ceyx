//! The tests of `GET /signin` and `GET /signin/return` (SGN-3.2, SGN-3.5, SGN-3.18, CON-43.4,
//! CON-45.1 to CON-45.5), one file per part, against one invented server with a store in
//! memory and a provider that answers what each test scripts.

mod accipiter;
mod arrival;
mod fakes;
mod issuers;
mod page;
mod place;
mod reasons;
mod refusal;
mod start;
mod success;

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::document::Identifier;
use ceyx_crypto::SignatureAlgorithm;
use ceyx_http_server::{
    ContentPolicy, CookieName, CookieValue, FoundRoute, Handler, InboundRequest, Reply, ReplyBody,
    RequestBody, RequestHead, RouteFound, SetCookie, StaticFile, Status,
};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_sign_in::attempt::{
    AttemptSettings, ClientIdentity, ClientProof, GroupsSource, ReturnAddress, SecretText,
    StartLimits,
};
use ceyx_sign_in::session::ConfiguredIssuers;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::session::{HeldSessions, SessionKeys};
use uuid::Uuid;

use super::{IdentitySettings, ProviderHolder, SignInEntry, SignInRoutes};
use crate::route_table;
use fakes::{FakeProvider, MemoryStore};

/// The request identifier of every test.
const REQUEST_ID: Uuid = Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);

/// The invented issuer.
const ISSUER: &str = "https://id.example.com";

/// Its discovery document.
const DISCOVERY: &str = "https://id.example.com/.well-known/openid-configuration";

/// Its authorization endpoint.
const AUTHORIZATION: &str = "https://id.example.com/authorize";

/// Its token endpoint.
const TOKEN_ENDPOINT: &str = "https://id.example.com/token";

/// The address of its keys.
const KEYS_ADDRESS: &str = "https://id.example.com/keys";

/// The invented client identifier of Ceyx.
const CLIENT_ID: &str = "ceyx";

/// The `x` of the public key that signed the tokens below (RFC 8037, appendix A.1).
const KEY_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The `state` of the first attempt: the base64url of 32 bytes 0x11.
const STATE: &str = "ERERERERERERERERERERERERERERERERERERERERERE";

/// The cookie of the first attempt: 32 bytes 0x44.
const ATTEMPT_COOKIE: &str = "4444444444444444444444444444444444444444444444444444444444444444";

/// An invented ID token for the first attempt, signed with the key of RFC 8037: issuer
/// [`ISSUER`], audience [`CLIENT_ID`], `sub` `person-0001`, the `nonce` of 32 bytes 0x22,
/// group `bi-authors`, valid at [`NOW_SECONDS`].
const ID_TOKEN: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2lkLmV4YW1wbGUu\
Y29tIiwic3ViIjoicGVyc29uLTAwMDEiLCJhdWQiOlsiY2V5eCJdLCJleHAiOjE4MDAwMDAzMDAsImlhdCI6MTc5OTk5\
OTk5MCwibm9uY2UiOiJJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJIiwibmFtZSI6IkFk\
YSBFeGFtcGxlIiwiZ3JvdXBzIjpbImJpLWF1dGhvcnMiXSwic2lkIjoicHJvdmlkZXItc2Vzc2lvbi0xIn0.dKocXGW_y\
8TEYuJPkQbE99VBmiNfcNJmsl-4vSCifnl6zvHyMRlOKyIAitMhbtbieKE80ibeJ5rARoBtJbdzBQ";

/// The same token with the group `visitors` only, which gives no role.
const ID_TOKEN_WITHOUT_ROLE: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2lkLmV4YW1wbGUu\
Y29tIiwic3ViIjoicGVyc29uLTAwMDEiLCJhdWQiOlsiY2V5eCJdLCJleHAiOjE4MDAwMDAzMDAsImlhdCI6MTc5OTk5\
OTk5MCwibm9uY2UiOiJJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJIiwibmFtZSI6IkFk\
YSBFeGFtcGxlIiwiZ3JvdXBzIjpbInZpc2l0b3JzIl0sInNpZCI6InByb3ZpZGVyLXNlc3Npb24tMSJ9.p-OrlysdJE3w\
0yBIcCzH-VyRzjG1EksAQkteyubEAEpKnIHHLoM2I4yO2VWxoEB34Xag-QdbfNbK43hIFAwpCw";

/// The instant the tokens are made for, in seconds since 1970.
const NOW_SECONDS: i128 = 1_800_000_000;

/// The randomness of the server: 32 bytes 0x11 (the `state`), 0x22 (the `nonce`), 0x33 (the
/// verifier), 0x44 (the attempt cookie), then varied bytes.
fn server_randomness() -> ScriptedRandomness {
    let first = [0x11, 0x22, 0x33, 0x44]
        .into_iter()
        .flat_map(|byte| [byte; 32]);
    let varied =
        (0..200_000_u32).map(|index| u8::try_from((index * 7 + index / 251) % 251).unwrap());
    ScriptedRandomness::new(first.chain(varied).collect())
}

/// The grants of a configuration of 0.4.0 that makes `bi-authors` authors.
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
         [[identity.issuers]]\nid = \"people\"\nissuer = \"{ISSUER}\"\nclient_id = \"{CLIENT_ID}\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
         signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
         [accipiter]\naddress = \"https://accipiter.example.com\"\n\n\
         [roles]\nauthors = [\"bi-authors\"]\n"
    );
    RoleGrants::from_configuration(&read(&text, &Registry::installation_0_4_0()).unwrap())
}

/// One invented server: its store, ports, provider and the state its requests share.
struct Server {
    /// The store.
    store: MemoryStore,
    /// The keys of `keys.sessions`.
    keys: SessionKeys,
    /// The clock.
    clock: ManualClock,
    /// The randomness of the requests.
    randomness: ScriptedRandomness,
    /// The randomness of the feed.
    feed_randomness: ScriptedRandomness,
    /// The provider.
    provider: FakeProvider,
    /// The issuer entries.
    entries: Vec<SignInEntry>,
    /// Their issuers.
    issuers: ConfiguredIssuers,
    /// The limits of starting.
    limits: Mutex<StartLimits>,
    /// The grants.
    grants: RoleGrants,
    /// The index of sessions.
    index: SessionIndex,
    /// The sessions held in memory.
    memory: tokio::sync::Mutex<HeldSessions>,
    /// What Accipiter says of a new token.
    accipiter: accipiter::Says,
    /// What the activity log records.
    recording: FakeRecording,
    /// The refusals counted without a session (CON-15.9).
    refusals: fakes::CountedRefusals,
}

/// A recorder of the activity log in memory, which fails when told to.
#[derive(Default)]
pub(super) struct FakeRecording {
    /// The acts recorded.
    pub(super) acts: Mutex<Vec<ceyx_activity_log::record::Act>>,
    /// Whether the next records fail with `CYX_ACT_UNAVAILABLE`.
    pub(super) failing: std::sync::atomic::AtomicBool,
}

impl ceyx_activity_log::record::Recording for FakeRecording {
    fn ended<'a>(
        &'a self,
        act: &'a ceyx_activity_log::record::Act,
        _: ceyx_activity_log::record::Ended<'a>,
    ) -> ceyx_activity_log::record::RecordFuture<'a> {
        let outcome = if self.failing.load(std::sync::atomic::Ordering::SeqCst) {
            let wait = ceyx_contracts::error::RetryAfterSeconds::new(5).unwrap();
            Err(ceyx_contracts::error::Failure::retry_after(
                ceyx_contracts::error::RetryAfterErrorCode::ACT_UNAVAILABLE,
                wait,
            ))
        } else {
            self.acts.lock().unwrap().push(act.clone());
            Ok(())
        };
        Box::pin(std::future::ready(outcome))
    }

    fn refused<'a>(
        &'a self,
        act: &'a ceyx_activity_log::record::Act,
        _: &'a ceyx_contracts::error::Failure,
    ) -> ceyx_activity_log::record::RecordFuture<'a> {
        self.acts.lock().unwrap().push(act.clone());
        Box::pin(std::future::ready(Ok(())))
    }
}

impl Server {
    /// A server whose provider answers discovery, keys and the token endpoint with `id_token`.
    fn new(id_token: &str) -> Self {
        let provider = FakeProvider::default();
        provider.answer(DISCOVERY, 200, &discovery_document());
        provider.answer(KEYS_ADDRESS, 200, &key_set());
        provider.answer(TOKEN_ENDPOINT, 200, &token_answer(id_token));
        Self::with_provider(provider, StartLimits::new(20, 10_000))
    }

    /// A server with `provider` and `limits`.
    fn with_provider(provider: FakeProvider, limits: StartLimits) -> Self {
        let start = WallTime::from_unix_nanoseconds(NOW_SECONDS * 1_000_000_000);
        Self {
            store: MemoryStore::default(),
            keys: SessionKeys::from_configured(&[SESSION_KEY.as_bytes()]).unwrap(),
            clock: ManualClock::new(start),
            randomness: server_randomness(),
            feed_randomness: ScriptedRandomness::new(vec![0x5a; 4_096]),
            provider,
            entries: vec![first_entry()],
            issuers: ConfiguredIssuers::new([ISSUER.to_owned()]),
            limits: Mutex::new(limits),
            grants: grants(),
            index: SessionIndex::new(),
            memory: tokio::sync::Mutex::new(HeldSessions::new()),
            accipiter: accipiter::Says::default(),
            recording: FakeRecording::default(),
            refusals: fakes::CountedRefusals::default(),
        }
    }

    /// The feed of the server, started.
    async fn feed(&self) -> tokio::sync::Mutex<FeedWriter<'_>> {
        let version = Version::parse("0.2.0").unwrap();
        let feed = FeedWriter::start(&self.store, &self.clock, &self.feed_randomness, version);
        tokio::sync::Mutex::new(feed.await.unwrap())
    }

    /// The handler of the two routes of the server, with `feed`.
    fn routes<'a, 'feed>(
        &'a self,
        feed: &'a tokio::sync::Mutex<FeedWriter<'feed>>,
    ) -> SignInRoutes<'a, 'feed> {
        SignInRoutes {
            store: &self.store,
            keys: &self.keys,
            clock: &self.clock,
            randomness: &self.randomness,
            server: ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-000000000001")
                .unwrap(),
            calls: &self.provider,
            entries: &self.entries,
            issuers: &self.issuers,
            limits: &self.limits,
            accipiter: &self.accipiter,
            grants: &self.grants,
            index: &self.index,
            feed,
            memory: &self.memory,
            session_limits: ceyx_sign_in::session::SessionLimits {
                idle: std::time::Duration::from_hours(2),
                longest: std::time::Duration::from_hours(12),
                screen_longest: None,
            },
            recorder: &self.recording,
            refusals: &self.refusals,
        }
    }

    /// The number of objects of the store under `sign_in_attempts/`: the steps of attempts.
    fn stored_attempts(&self) -> usize {
        let names = self.store.names();
        names
            .iter()
            .filter(|name| name.starts_with("sign_in_attempts/"))
            .count()
    }
}

/// The issuer entry of the invented issuer, the first.
fn first_entry() -> SignInEntry {
    SignInEntry {
        identity: IdentitySettings {
            issuer: ISSUER.to_owned(),
            client: ClientIdentity::new(
                CLIENT_ID.to_owned(),
                ClientProof::Secret(SecretText::new("invented secret".to_owned())),
            ),
            algorithms: vec![SignatureAlgorithm::EdDsa],
            groups_from: GroupsSource::IdToken,
            groups_claim: "groups".to_owned(),
            group_prefix: String::new(),
        },
        attempts: AttemptSettings {
            entry: Identifier::parse("people").unwrap(),
            return_address: ReturnAddress::of_server("https://ceyx.example.com"),
            resource: None,
            life: Duration::from_mins(10),
        },
        provider: ProviderHolder::new(),
    }
}

/// The discovery document of the invented issuer.
fn discovery_document() -> String {
    format!(
        r#"{{"issuer":"{ISSUER}","authorization_endpoint":"{AUTHORIZATION}","token_endpoint":"{TOKEN_ENDPOINT}","jwks_uri":"{KEYS_ADDRESS}"}}"#
    )
}

/// The key set of the invented issuer.
fn key_set() -> String {
    format!(r#"{{"keys":[{{"kty":"OKP","crv":"Ed25519","kid":"key-1","x":"{KEY_X}"}}]}}"#)
}

/// The answer of the token endpoint with `id_token`.
fn token_answer(id_token: &str) -> String {
    format!(
        r#"{{"token_type":"Bearer","access_token":"invented-access-token","expires_in":300,"id_token":"{id_token}"}}"#
    )
}

/// The request `GET target` with `headers`, with the route it finds in the real table.
fn request(target: &str, headers: &[(&str, &str)]) -> InboundRequest {
    let table = route_table().unwrap();
    let path = target.split('?').next().unwrap();
    let RouteFound::Route(route) = table.find("GET", path) else {
        panic!("GET {target} finds no route");
    };
    InboundRequest {
        request_id: REQUEST_ID,
        head: RequestHead {
            method: "GET".to_owned(),
            target: target.to_owned(),
            headers: headers
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route: FoundRoute::Route(route.clone()),
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7)),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The answer of `routes` to `GET target` with `headers`.
async fn get(routes: &SignInRoutes<'_, '_>, target: &str, headers: &[(&str, &str)]) -> Reply {
    routes.handle(request(target, headers)).await
}

/// The target of the provider's valid answer to the first attempt.
fn valid_return() -> String {
    format!("/signin/return?state={STATE}&code=invented-code&iss=https%3A%2F%2Fid.example.com")
}

/// The header of the cookie of the first attempt.
fn attempt_cookie() -> String {
    format!("__Host-ceyx-signin={ATTEMPT_COOKIE}")
}

/// The page whose body is `body` (CON-45.3).
fn page(body: &str) -> Reply {
    Reply::new(
        Status::Ok,
        ReplyBody::File(StaticFile {
            media_type: "text/html; charset=utf-8".to_owned(),
            policy: ContentPolicy::Application,
            bytes: body.as_bytes().to_vec(),
            compressed: Vec::new(),
        }),
    )
}

/// The page that navigates to the address written `written` as an attribute value.
fn page_to(written: &str) -> Reply {
    page(&format!(
        "<!doctype html><meta http-equiv=\"refresh\" content=\"0;url={written}\">"
    ))
}

/// The page of a failure with `code` in the request of the tests (CON-43.4).
fn failure_page_of(code: &str) -> Reply {
    page_to(&format!("/#signin?code={code}&amp;request={REQUEST_ID}"))
}

/// The attempt cookie cleared (CON-45.4).
const fn attempt_cleared() -> SetCookie {
    SetCookie::Clear(CookieName::SignInAttempt)
}

/// A session cookie set to some value; its `Debug` is that of every session cookie set.
fn some_session_cookie() -> SetCookie {
    let value = CookieValue::new(&ScriptedRandomness::new(vec![0; 32])).unwrap();
    SetCookie::Set(CookieName::Session, value)
}

/// Whether `reply` equals `expected` but for the value of a cookie, which neither shows.
fn same_but_cookie_values(reply: &Reply, expected: &Reply) -> bool {
    format!("{reply:?}") == format!("{expected:?}")
}
