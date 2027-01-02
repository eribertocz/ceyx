//! The tests of `GET` and `PATCH /me`, `GET /me/sessions` and `DELETE /me/sessions/{session}`
//! (CON-19, CON-44, CON-46, SGN-4.6), one file per part, against one invented server with a
//! store in memory and sessions written as sign-in writes them.

mod change;
mod favorites;
mod person;
mod sessions;
mod store;
mod stored;

use std::net::{IpAddr, Ipv4Addr};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::generated::{
    PersonDocument, SessionsSessionDevice, SessionsSessionKind, Uuid, write_person,
};
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, ReplyBody, RequestBody, RequestHead, RouteFound,
    Status,
};
use ceyx_index::session::{SessionEntry, SessionIndex, SessionPerson};
use ceyx_roles::{Groups, Role};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::SecretText;
use ceyx_sign_in::session::{ConfiguredIssuers, SessionRecord, SessionTokens};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::person::read_person;
use ceyx_storage::session::{
    HeldSessions, SealedSteps, SessionIdentifier, SessionKeys, TokenGeneration,
};

use super::MeRoutes;
use super::record::{hexadecimal, person_sequence};
use crate::route_table;
use store::MemoryStore;

/// The invented issuer.
const ISSUER: &str = "https://login.example.invalid/tenant";

/// The invented subject of the person of every test.
const SUBJECT: &str = "a1b2c3d4-person-0002";

/// The invented subject of another person.
const OTHER_SUBJECT: &str = "a1b2c3d4-person-0003";

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The instant of the clock, 2026-12-14T09:41:30Z, in seconds since 1970.
const NOW_SECONDS: i128 = 1_797_241_290;

/// The nanoseconds of a second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// One invented server: its store, ports, index and the sessions it holds.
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
    /// The index of sessions.
    index: SessionIndex,
    /// The issuers configured.
    issuers: ConfiguredIssuers,
    /// The sessions held in memory.
    memory: tokio::sync::Mutex<HeldSessions>,
    /// The form of the names of folders.
    forms: ceyx_index::library::TextNameForm,
    /// The roles of the groups: `everyone` readers, `bi-authors` authors.
    roles: ceyx_roles::RoleGrants,
    /// What the server keeps of the folder tree.
    kept: ceyx_storage::tree::KeptTree,
}

/// The roles of the groups of the tests: `everyone` readers and `bi-authors` authors.
fn roles() -> ceyx_roles::RoleGrants {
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
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [roles]\nauthors = [\"bi-authors\"]\nreaders = [\"everyone\"]\n"
    );
    let registry = ceyx_configuration::Registry::installation_0_2_0();
    ceyx_roles::RoleGrants::from_configuration(&ceyx_configuration::read(&text, &registry).unwrap())
}

/// What a session is opened with.
struct Opening<'a> {
    /// The byte its 32 bytes of identifier repeat.
    byte: u8,
    /// The subject of its person, at [`ISSUER`].
    subject: &'a str,
    /// Its device kind.
    device: SessionsSessionDevice,
    /// Its role.
    role: Role,
    /// When it started, in seconds after [`NOW_SECONDS`].
    started: i128,
    /// When it was last used, in seconds after [`NOW_SECONDS`].
    used: i128,
}

impl Opening<'_> {
    /// A session of the identifier of 32 bytes `byte` of the person of [`SUBJECT`], a reader
    /// on a computer, started and last used at [`NOW_SECONDS`].
    const fn computer(byte: u8) -> Self {
        Self {
            byte,
            subject: SUBJECT,
            device: SessionsSessionDevice::Computer,
            role: Role::Reader,
            started: 0,
            used: 0,
        }
    }
}

/// A session written as sign-in writes one: its cookie and the name of its sequence.
struct OpenSession {
    /// The value of the `Cookie` header that carries it.
    cookie: String,
    /// Its handle: the digits of the name of its sequence (CON-44.2).
    handle: String,
}

impl Server {
    /// A server with no session and no record, at [`NOW_SECONDS`].
    fn new() -> Self {
        let varied =
            (0..400_000_u32).map(|index| u8::try_from((index * 7 + index / 251) % 251).unwrap());
        Self {
            store: MemoryStore::default(),
            keys: SessionKeys::from_configured(&[SESSION_KEY.as_bytes()]).unwrap(),
            clock: ManualClock::new(at_seconds(0)),
            randomness: ScriptedRandomness::new(varied.collect()),
            feed_randomness: ScriptedRandomness::new(vec![0x5a; 4_096]),
            index: SessionIndex::new(),
            issuers: ConfiguredIssuers::new([ISSUER.to_owned()]),
            memory: tokio::sync::Mutex::new(HeldSessions::new()),
            forms: ceyx_index::library::TextNameForm::new().unwrap(),
            roles: roles(),
            kept: ceyx_storage::tree::KeptTree::default(),
        }
    }

    /// The feed of the server, started.
    async fn feed(&self) -> tokio::sync::Mutex<FeedWriter<'_>> {
        let version = Version::parse("0.2.0").unwrap();
        let feed = FeedWriter::start(&self.store, &self.clock, &self.feed_randomness, version);
        tokio::sync::Mutex::new(feed.await.unwrap())
    }

    /// The handler of the server over `feed`.
    fn routes<'a, 'feed>(
        &'a self,
        feed: &'a tokio::sync::Mutex<FeedWriter<'feed>>,
    ) -> MeRoutes<'a, 'feed> {
        MeRoutes {
            store: &self.store,
            keys: &self.keys,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-0000000000aa").unwrap(),
            index: &self.index,
            feed,
            memory: &self.memory,
            // The longest times the configuration allows (CFG-3.10, CFG-3.11): the sessions
            // of these tests start up to 36 hours before their requests.
            session_limits: ceyx_sign_in::session::SessionLimits {
                idle: std::time::Duration::from_hours(24),
                longest: std::time::Duration::from_hours(7 * 24),
                screen_longest: None,
            },
            issuers: &self.issuers,
            forms: &self.forms,
            roles: &self.roles,
            kept: &self.kept,
        }
    }

    /// The sealed steps of the server.
    fn steps(&self) -> SealedSteps<'_> {
        SealedSteps {
            store: &self.store,
            keys: &self.keys,
            clock: &self.clock,
            randomness: &self.randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-0000000000aa").unwrap(),
        }
    }

    /// Writes the session `opening` and holds it in the index, as sign-in does (SGN-4.2,
    /// SGN-4.10).
    async fn open(&self, opening: Opening<'_>) -> OpenSession {
        let bits = [opening.byte; 32];
        let identifier = SessionIdentifier::from_bytes(bits);
        let sequence = identifier.sequence().unwrap();
        let record = SessionRecord {
            entry: SessionEntry {
                person: SessionPerson::new(ISSUER.to_owned(), opening.subject.to_owned()),
                sid: None,
                kind: SessionsSessionKind::Person,
                started: at_seconds(opening.started),
            },
            role: opening.role,
            groups: Groups::from_claim(Some(&Node::List(vec![Node::Text("everyone".to_owned())]))),
            device: opening.device,
            last_used: at_seconds(opening.used),
            tokens: SessionTokens {
                access_token: SecretText::new("invented-access-token-0001".to_owned()),
                refresh_token: None,
                access_expires: None,
                generation: TokenGeneration::FIRST,
                acceptance: TokenAcceptance::Accepted,
            },
            openings: Vec::new(),
        };
        let step = record.step().unwrap();
        self.steps()
            .write(&sequence, None, step)
            .await
            .unwrap()
            .unwrap();
        self.index.created(sequence.clone(), record.entry).unwrap();
        OpenSession {
            cookie: format!("__Host-Http-ceyx-session={}", hexadecimal(&bits)),
            handle: sequence
                .as_str()
                .strip_prefix("sessions/")
                .unwrap()
                .to_owned(),
        }
    }

    /// The record of the person of [`SUBJECT`] in the store, with the number of its last step.
    async fn stored(&self) -> (Option<PersonDocument>, u64) {
        let person = SessionPerson::new(ISSUER.to_owned(), SUBJECT.to_owned());
        let held = read_person(&self.store, &person_sequence(&person).unwrap())
            .await
            .unwrap();
        let number = held.last().map_or(0, |step| step.number().get());
        (held.record().cloned(), number)
    }
}

/// The instant `seconds` after [`NOW_SECONDS`].
fn at_seconds(seconds: i128) -> WallTime {
    WallTime::from_unix_nanoseconds((NOW_SECONDS + seconds) * NANOSECONDS_PER_SECOND)
}

/// A request `method target` with the session `cookie` and the JSON body `body`.
fn request(method: &str, target: &str, cookie: Option<&str>, body: &str) -> InboundRequest {
    let table = route_table().unwrap();
    let route = match table.find(method, target) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        _ => panic!("no route {method} {target}"),
    };
    let mut headers = vec![("Content-Type".to_owned(), b"application/json".to_vec())];
    if let Some(cookie) = cookie {
        headers.push(("Cookie".to_owned(), cookie.as_bytes().to_vec()));
    }
    InboundRequest {
        request_id: uuid::Uuid::from_u128(7),
        head: RequestHead {
            method: method.to_owned(),
            target: target.to_owned(),
            headers,
        },
        route,
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(body.as_bytes().to_vec()),
    }
}

/// The reply of `routes` to `request`.
async fn reply_of(routes: &MeRoutes<'_, '_>, request: InboundRequest) -> Reply {
    routes.handle(request).await
}

/// The answer 200 with `record` and the state `state` (CON-46.1, CON-46.4).
fn record_reply(record: &PersonDocument, state: u64) -> Reply {
    let bytes = canonical_bytes(&write_person(record));
    Reply::new(Status::Ok, ReplyBody::Json(bytes)).with_entity_tag(state)
}
