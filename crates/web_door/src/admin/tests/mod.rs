//! The tests of the routes of Administration (CON-67), through their handler, over a store in
//! memory, with the sessions of the server and what Health reads invented.

mod download;
mod health;
mod people;
mod sessions;
pub(crate) mod store;

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Mutex as StdMutex;
use std::time::Duration;

use ceyx_activity_log::read::{Filters, read_page};
use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityRecordAct, ActivityRecordOutcome, Date, PersonContract, PersonDocument,
    PersonPersonIdentity, PersonPreferences, SessionsSessionDevice, SessionsSessionKind,
    Uuid as ContractUuid,
};
use ceyx_crypto::JsonWebKeySet;
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, RequestBody, RequestHead, RouteFound,
};
use ceyx_index::library::{Freshness, LibraryIndex, TextNameForm};
use ceyx_index::session::{SessionEntry, SessionPerson};
use ceyx_roles::{Groups, Role};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::SecretText;
use ceyx_sign_in::session::{SessionRecord, SessionTokens};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::person::{change_person, read_person};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, SequenceName, StepWriter};
use ceyx_storage::session::TokenGeneration;
use ceyx_telemetry::Metrics;
use ceyx_text::collation::InterfaceLanguage;
use tokio::sync::Mutex;

use super::folders::person_digits;
use super::{
    AdminAsker, AdminFuture, AdminRoutes, AdminSessions, HealthFuture, HealthPorts, LiveSession,
    NamedGroups, Observed,
};
use crate::cursor::CursorKeys;
use crate::route_table;
use store::MemoryStore;

/// The first instant of the tests: 2026-12-18T09:00:00Z.
const START_NANOSECONDS: i128 = 1_797_584_400_000_000_000;

/// The issuer of the people of the tests, invented.
const ISSUER: &str = "https://id.example.test";

/// The key of `keys.sessions` of the tests, invented.
const SESSION_KEY: &[u8] = b"0f0e0d0c0b0a09080706050403020100f0e0d0c0b0a090807060504030201000";

/// The table `roles` of the tests: `bi-admins` administrators, `sales` authors, `bi-readers`
/// readers, `sales` shareable.
const ROLES: &str = "[roles]\nadministrators = [\"bi-admins\"]\nauthors = [\"sales\"]\n\
     readers = [\"bi-readers\"]\nshareable_groups = [{ group = \"sales\", name = \"Sales\" }]\n";

/// `value`, kept for the whole test.
fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

/// No content is condemned.
pub(crate) struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// An index that is never behind.
struct Fresh;

impl Freshness for Fresh {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// The sessions of the server, invented: who asks, the live sessions of each person, and the
/// sessions ended.
#[derive(Default)]
struct Sessions {
    /// Who asks.
    asker: StdMutex<Option<AdminAsker>>,
    /// The live sessions, by person.
    live: StdMutex<BTreeMap<SessionPerson, Vec<LiveSession>>>,
    /// The sessions ended.
    ended: StdMutex<Vec<SequenceName>>,
}

impl AdminSessions for Sessions {
    fn asker_of<'r>(&'r self, _: &'r RequestHead) -> AdminFuture<'r, AdminAsker> {
        let asker = self.asker.lock().unwrap().clone();
        Box::pin(std::future::ready(asker.ok_or_else(|| {
            Failure::new(ceyx_contracts::error::ErrorCode::SIGN_SESSION_ENDED)
        })))
    }

    fn live_sessions<'r>(&'r self, person: &'r SessionPerson) -> AdminFuture<'r, Vec<LiveSession>> {
        let ended = self.ended.lock().unwrap().clone();
        let live = self
            .live
            .lock()
            .unwrap()
            .get(person)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|session| !ended.contains(&session.sequence))
            .collect();
        Box::pin(std::future::ready(Ok(live)))
    }

    fn end_session<'r>(&'r self, sequence: &'r SequenceName) -> AdminFuture<'r, bool> {
        let live = self
            .live
            .lock()
            .unwrap()
            .values()
            .flatten()
            .any(|session| session.sequence == *sequence);
        let mut ended = self.ended.lock().unwrap();
        let was = live && !ended.contains(sequence);
        if was {
            ended.push(sequence.clone());
        }
        Box::pin(std::future::ready(Ok(was)))
    }
}

/// What Health reads, invented.
struct Observing(StdMutex<Observed>);

impl HealthPorts for Observing {
    fn observed(&self) -> HealthFuture<'_> {
        let observed = self.0.lock().unwrap().clone();
        Box::pin(std::future::ready(Ok(observed)))
    }
}

/// A server of the tests: what its routes use, kept for the whole test.
struct Server {
    /// The store.
    store: &'static MemoryStore,
    /// The clock.
    clock: &'static ManualClock,
    /// The writer of steps.
    writer: &'static StepWriter<'static>,
    /// The recorder.
    recorder: &'static Recorder<'static>,
    /// The feed.
    feed: &'static Mutex<FeedWriter<'static>>,
    /// The index.
    index: &'static LibraryIndex,
    /// The form of names.
    forms: &'static TextNameForm,
    /// The sessions of the server.
    sessions: &'static Sessions,
    /// What Health reads.
    health: &'static Observing,
    /// The groups the configuration names.
    groups: &'static NamedGroups,
}

impl Server {
    /// A server with an empty store, asked by `asker`.
    async fn new(asker: AdminAsker) -> Self {
        let store: &'static MemoryStore = kept(MemoryStore::default());
        let clock = kept(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        )));
        let bytes = (0..1_048_576_u32)
            .map(|index| u8::try_from(index.wrapping_mul(7) % 251).unwrap())
            .collect();
        let randomness = kept(ScriptedRandomness::new(bytes));
        let server = ContractUuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap();
        let writer = kept(StepWriter {
            store,
            clock,
            randomness,
            server: server.clone(),
        });
        let recorder = kept(Recorder::new(
            StepWriter {
                store,
                clock,
                randomness,
                server,
            },
            Metrics::disabled(),
        ));
        let feed = FeedWriter::start(store, clock, randomness, Version::parse("0.3.0").unwrap())
            .await
            .unwrap();
        let sessions = kept(Sessions::default());
        *sessions.asker.lock().unwrap() = Some(asker);
        Self {
            store,
            clock,
            writer,
            recorder,
            feed: kept(Mutex::new(feed)),
            index: kept(LibraryIndex::new()),
            forms: kept(TextNameForm::new().unwrap()),
            sessions,
            health: kept(Observing(StdMutex::new(health::observed()))),
            groups: kept(named_groups()),
        }
    }

    /// The routes of the server.
    fn routes(&self) -> AdminRoutes<'static, 'static> {
        AdminRoutes {
            store: self.store,
            clock: self.clock,
            randomness: self.writer.randomness,
            server: self.writer.server.clone(),
            feed: self.feed,
            recorder: self.recorder,
            sessions: self.sessions,
            library: self.index,
            freshness: kept(Fresh),
            forms: self.forms,
            condemned: kept(NoneCondemned),
            levels: 8,
            keep_trash: Duration::from_hours(30 * 24),
            keep_unused: Duration::from_hours(90 * 24),
            keep_activity_days: 400,
            groups: self.groups,
            cursors: kept(CursorKeys::from_configured(&[SESSION_KEY]).unwrap()),
            health: self.health,
            published_keys: kept(JsonWebKeySet::read(b"{\"keys\":[]}").unwrap()),
        }
    }

    /// The reply to `method target`, after the index has read storage again.
    async fn ask(&self, method: &str, target: &str) -> Reply {
        self.index.rebuild(self.store, self.forms).await.unwrap();
        self.routes().handle(request(method, target)).await
    }

    /// Writes the record of the person `subject`, named `name`, last signed in on `day`, and
    /// answers the name of their sequence.
    async fn person(&self, subject: &str, name: Option<&str>, day: &str) -> String {
        let digits = person_digits(ISSUER, subject);
        let sequence = SequenceName::new(&format!("people/{digits}")).unwrap();
        let on = read_person(self.store, &sequence).await.unwrap();
        let record = PersonDocument {
            contract: PersonContract::CeyxPerson,
            contract_version: "1.0.0".to_owned(),
            email: None,
            favorites: None,
            id: PersonPersonIdentity {
                issuer: ISSUER.to_owned(),
                subject: subject.to_owned(),
            },
            last_sign_in: Date::parse(day).unwrap(),
            name: name.map(str::to_owned),
            pinned: None,
            preferences: preferences(),
            recent: None,
        };
        change_person(self.writer, &sequence, &on, &record)
            .await
            .unwrap();
        digits
    }

    /// Gives the person `subject` a live session of `byte`, of `role` in `groups`, started
    /// `started` seconds after the start.
    fn session(&self, subject: &str, byte: u8, role: Role, groups: &[&str], started: i128) {
        let person = SessionPerson::new(ISSUER.to_owned(), subject.to_owned());
        let sequence = SequenceName::new(&format!("sessions/{}", hex(byte))).unwrap();
        let record = session_record(&person, role, groups, started);
        self.sessions
            .live
            .lock()
            .unwrap()
            .entry(person)
            .or_default()
            .push(LiveSession { sequence, record });
    }

    /// The acts recorded, as `(act, outcome, error)`, newest first.
    async fn recorded(&self) -> Vec<(ActivityRecordAct, ActivityRecordOutcome, Option<String>)> {
        let page = read_page(self.store, &Filters::default(), 200)
            .await
            .unwrap();
        page.records
            .into_iter()
            .map(|record| (record.act, record.outcome, record.error))
            .collect()
    }
}

/// The handle of 32 bytes `byte`.
fn hex(byte: u8) -> String {
    format!("{byte:02x}").repeat(32)
}

/// The preferences of a record: none.
fn preferences() -> PersonPreferences {
    PersonPreferences {
        default_navigation: None,
        density: None,
        editor: None,
        formats: None,
        high_contrast: None,
        language: None,
        navigation: None,
        patterns: None,
        reduced_motion: None,
        shortcuts: None,
        side_bar: None,
        theme: None,
    }
}

/// The groups `names`.
fn groups(names: &[&str]) -> Groups {
    let claim = ceyx_contracts::document::Node::List(
        names
            .iter()
            .map(|name| ceyx_contracts::document::Node::Text((*name).to_owned()))
            .collect(),
    );
    Groups::from_claim(Some(&claim))
}

/// What is kept of a session of `person`, of `role` in `in_groups`, started `started` seconds
/// after the start.
fn session_record(
    person: &SessionPerson,
    role: Role,
    in_groups: &[&str],
    started: i128,
) -> SessionRecord {
    let at = WallTime::from_unix_nanoseconds(START_NANOSECONDS + started * 1_000_000_000);
    SessionRecord {
        entry: SessionEntry {
            person: person.clone(),
            sid: None,
            kind: SessionsSessionKind::Person,
            started: at,
        },
        role,
        groups: groups(in_groups),
        device: SessionsSessionDevice::Phone,
        last_used: at,
        tokens: SessionTokens {
            access_token: SecretText::new("access-token-invented".to_owned()),
            refresh_token: None,
            access_expires: None,
            generation: TokenGeneration::new(1).unwrap(),
            acceptance: TokenAcceptance::Accepted,
        },
        openings: Vec::new(),
    }
}

/// The groups the configuration of the tests names.
fn named_groups() -> NamedGroups {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n[server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n[identity]\n\
         issuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n[keys]\n\
         sessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\
         signing = [{{ file = \"/run/ceyx/signing.pem\" }}]\n\n[accipiter]\n\
         resource = \"https://accipiter.example.com\"\n\n{ROLES}"
    );
    NamedGroups::from_configuration(&read(&text, &Registry::installation_0_3_0()).unwrap())
}

/// The person `subject` asking, of `role` in `in_groups`, on the session of `byte`.
fn asker(subject: &str, role: Role, in_groups: &[&str], byte: u8) -> AdminAsker {
    AdminAsker {
        person: SessionPerson::new(ISSUER.to_owned(), subject.to_owned()),
        role,
        groups: groups(in_groups),
        screen: false,
        session: SequenceName::new(&format!("sessions/{}", hex(byte))).unwrap(),
        language: InterfaceLanguage::English,
    }
}

/// The administrator of the tests.
fn administrator() -> AdminAsker {
    asker("ada", Role::Administrator, &["bi-admins"], 0xad)
}

/// A reader of the tests.
fn reader() -> AdminAsker {
    asker("rui", Role::Reader, &["bi-readers"], 0x7e)
}

/// The request `method target`.
pub(crate) fn request(method: &str, target: &str) -> InboundRequest {
    let table = route_table().unwrap();
    let path = target.split('?').next().unwrap();
    let route = match table.find(method, path) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        _ => panic!("{method} {path} finds no route"),
    };
    InboundRequest {
        request_id: uuid::Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0007),
        head: RequestHead {
            method: method.to_owned(),
            target: target.to_owned(),
            headers: Vec::new(),
        },
        route,
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The JSON text the reply answers.
fn body_of(reply: &Reply) -> String {
    let text = format!("{reply:?}");
    let start = text.find("Json([").expect("a JSON body") + "Json([".len();
    let end = start + text[start..].find("])").unwrap();
    let bytes: Vec<u8> = text[start..end]
        .split(", ")
        .map(|byte| byte.parse().unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

/// The code of the failure `reply` answers, or `None` for an answer that succeeded.
fn code_of(reply: &Reply) -> Option<String> {
    let text = format!("{reply:?}");
    let at = text.find("code: \"CYX_")? + "code: \"".len();
    Some(text[at..at + text[at..].find('"')?].to_owned())
}

/// Whether `reply` is 204 with no body.
fn is_no_content(reply: &Reply) -> bool {
    let text = format!("{reply:?}");
    text.contains("NoContent") && text.contains("Empty")
}

/// Every value of the text member `name` in `body`, in order.
fn members(body: &str, name: &str) -> Vec<String> {
    let key = format!("\"{name}\":\"");
    body.match_indices(&key)
        .map(|(at, _)| {
            let start = at + key.len();
            body[start..start + body[start..].find('"').unwrap()].to_owned()
        })
        .collect()
}
