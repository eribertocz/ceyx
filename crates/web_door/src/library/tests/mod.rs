//! The tests of the routes of the library, through their handler (CON-26.6, CON-13.4, ERR-1.5,
//! CON-16.5, CON-62 to CON-66, EXP-7.8), over a store in memory.

mod acted;
mod acts;
mod entry_acts;
mod folder_acts;
mod imports_counted;
mod lists;
mod model_names;
mod panels;
mod previews;
mod publishing;
mod refusals;
mod refused;
mod routes;
mod store;
mod versions;

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_open_json_object,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid as ContractUuid;
use ceyx_delivery::{CatalogFuture, CatalogOfPerson};
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, RequestBody, RequestHead, RouteFound,
};
use ceyx_index::library::{Freshness, LibraryIndex, TextNameForm};
use ceyx_library::import::ImportSlots;
use ceyx_roles::{DeclaredGroups, Groups, Person, Role, RoleGrants};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, SequenceName, StepWriter};
use ceyx_storage::tree::FolderOwner;
use ceyx_telemetry::Metrics;
use ceyx_text::collation::InterfaceLanguage;
use tokio::sync::Mutex;

use super::{ActedOn, LibraryPerson, LibraryRoutes, LibrarySessions, OwnerFuture, PersonFuture};
use crate::cursor::CursorKeys;
use crate::route_table;
use store::MemoryStore;

/// The first instant of the tests: 2026-12-18T09:00:00Z.
const START_NANOSECONDS: i128 = 1_797_584_400_000_000_000;

/// The issuer of the people of the tests, invented.
const ISSUER: &str = "https://id.example.test";

/// The key of `keys.sessions` of the tests, invented.
const SESSION_KEY: &[u8] = b"0f0e0d0c0b0a09080706050403020100f0e0d0c0b0a090807060504030201000";

/// The configuration of the tests: `bi-admins` administrators, `sales` authors, `bi-readers`
/// readers; `sales` and `bi-readers` declared.
const CONFIGURATION: &str = "[storage]\nfolder = {FOLDER}\n\n\
     [server]\naddress = \"https://ceyx.example.com\"\n\
     tls_certificate = { file = \"/run/ceyx/certificate.pem\" }\n\
     tls_key = { file = \"/run/ceyx/key.pem\" }\n\n\
     [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
     client_secret = { env = \"CEYX_CLIENT_SECRET\" }\n\n\
     [keys]\nsessions = [{ env = \"CEYX_SESSION_KEY\" }]\n\
     signing = [{ file = \"/run/ceyx/signing.pem\" }]\n\n\
     [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
     [roles]\nadministrators = [\"bi-admins\"]\nauthors = [\"sales\"]\n\
     readers = [\"bi-readers\"]\n\
     shareable_groups = [{ group = \"sales\", name = \"Sales\" }, \
     { group = \"bi-readers\", name = \"Readers\" }]\n";

/// No content is condemned.
struct NoneCondemned;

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

/// Nobody has a catalog.
struct NoCatalog;

impl CatalogOfPerson for NoCatalog {
    fn catalog<'a>(&'a self, _: &'a Person, _: InterfaceLanguage) -> CatalogFuture<'a> {
        Box::pin(std::future::ready(Ok(None)))
    }

    fn changed(&self, _: &Person) {}
}

/// The person every request of a test is asked by, and what the acts done told the streams.
struct AskedBy(LibraryPerson, &'static std::sync::Mutex<Vec<ActedOn>>);

impl LibrarySessions for AskedBy {
    fn acted(&self, on: ActedOn) {
        self.1.lock().unwrap().push(on);
    }

    fn person_of<'r>(&'r self, _: &'r RequestHead) -> PersonFuture<'r> {
        Box::pin(std::future::ready(Ok(self.0.clone())))
    }

    fn new_owner<'r>(&'r self, _: &'r FolderOwner) -> OwnerFuture<'r> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

/// `value`, kept for the whole test.
fn kept<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

/// The person `subject` of `role` in `groups`.
fn someone(subject: &str, role: Role, groups: &[&str]) -> LibraryPerson {
    let claim = ceyx_contracts::document::Node::List(
        groups
            .iter()
            .map(|group| ceyx_contracts::document::Node::Text((*group).to_owned()))
            .collect(),
    );
    LibraryPerson {
        person: Person {
            issuer: ISSUER.to_owned(),
            subject: subject.to_owned(),
        },
        role,
        groups: Groups::from_claim(Some(&claim)),
        screen: false,
        name: None,
        language: InterfaceLanguage::English,
    }
}

/// The administrator of the tests.
fn administrator() -> LibraryPerson {
    someone("ada", Role::Administrator, &["bi-admins"])
}

/// A reader of the tests.
fn reader() -> LibraryPerson {
    someone("rui", Role::Reader, &["bi-readers"])
}

/// A server of the tests: what its routes use, kept for the whole test.
struct Server {
    /// The store.
    store: &'static MemoryStore,
    /// The writer of steps.
    writer: &'static StepWriter<'static>,
    /// The recorder.
    recorder: &'static Recorder<'static>,
    /// The feed.
    feed: &'static Mutex<FeedWriter<'static>>,
    /// The roles.
    roles: &'static RoleGrants,
    /// The declared groups.
    declared: &'static DeclaredGroups,
    /// The index.
    index: &'static LibraryIndex,
    /// The form of names.
    forms: &'static TextNameForm,
    /// The imports.
    slots: &'static ImportSlots,
    /// The keys of the cursors.
    cursors: &'static CursorKeys,
    /// What the acts done told the streams (CON-14.13).
    acted: &'static std::sync::Mutex<Vec<ActedOn>>,
}

/// The configuration of the tests, declaring `groups` too.
fn configuration_declaring(groups: &[String]) -> Configuration {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let declared: Vec<String> = groups
        .iter()
        .enumerate()
        .map(|(index, group)| format!("{{ group = \"{group}\", name = \"Declared {index}\" }}, "))
        .collect();
    let listed = format!("shareable_groups = [{}", declared.concat());
    let text = CONFIGURATION
        .replace("{FOLDER}", folder)
        .replace("shareable_groups = [", &listed);
    read(&text, &Registry::installation_0_3_0()).unwrap()
}

impl Server {
    /// A server with an empty store.
    async fn new() -> Self {
        Self::declaring(&[]).await
    }

    /// A server with an empty store, whose configuration declares `groups` too.
    async fn declaring(groups: &[String]) -> Self {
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
        let recorder_steps = StepWriter {
            store,
            clock,
            randomness,
            server,
        };
        let recorder = kept(Recorder::new(recorder_steps, Metrics::disabled()));
        let feed = FeedWriter::start(store, clock, randomness, Version::parse("0.3.0").unwrap())
            .await
            .unwrap();
        let configuration = configuration_declaring(groups);
        Self {
            store,
            writer,
            recorder,
            feed: kept(Mutex::new(feed)),
            roles: kept(RoleGrants::from_configuration(&configuration)),
            declared: kept(DeclaredGroups::from_configuration(&configuration)),
            index: kept(LibraryIndex::new()),
            forms: kept(TextNameForm::new().unwrap()),
            slots: kept(ImportSlots::new(2)),
            cursors: kept(CursorKeys::from_configured(&[SESSION_KEY]).unwrap()),
            acted: kept(std::sync::Mutex::new(Vec::new())),
        }
    }

    /// The routes, asked by `person`.
    fn routes(&self, person: LibraryPerson) -> LibraryRoutes<'static> {
        LibraryRoutes {
            writer: self.writer,
            feed: self.feed,
            recorder: self.recorder,
            forms: self.forms,
            roles: self.roles,
            declared: self.declared,
            condemned: kept(NoneCondemned),
            levels: 8,
            keep_trash: Duration::from_hours(30 * 24),
            index: self.index,
            freshness: kept(Fresh),
            slots: self.slots,
            cursors: self.cursors,
            metrics: kept(ceyx_telemetry::Metrics::disabled()),
            sessions: kept(AskedBy(person, self.acted)),
            catalogs: kept(NoCatalog),
            check: kept(ceyx_edits::DefinitionCheck::default()),
            edits: kept(ceyx_edits::NoEditYet),
        }
    }

    /// The reply to `method target` with `body` of `content_type`, asked by `person`, after the
    /// index has read storage again.
    async fn ask(
        &self,
        person: LibraryPerson,
        method: &str,
        target: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> Reply {
        self.index.rebuild(self.store, self.forms).await.unwrap();
        let routes = self.routes(person);
        routes
            .handle(request(method, target, content_type, body))
            .await
    }

    /// The reply to `method target` with the JSON `body`, asked by `person`.
    async fn json(&self, person: LibraryPerson, method: &str, target: &str, body: &str) -> Reply {
        self.ask(
            person,
            method,
            target,
            "application/json",
            body.as_bytes().to_vec(),
        )
        .await
    }

    /// The reply to `GET target`, asked by `person`.
    async fn get(&self, person: LibraryPerson, target: &str) -> Reply {
        self.ask(person, "GET", target, "application/json", Vec::new())
            .await
    }
}

/// The request `method target` with `body` of `content_type`.
fn request(method: &str, target: &str, content_type: &str, body: Vec<u8>) -> InboundRequest {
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
            headers: vec![("Content-Type".to_owned(), content_type.as_bytes().to_vec())],
        },
        route,
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(body),
    }
}

/// The JSON text the reply answers.
fn body_of(reply: &Reply) -> String {
    let text = format!("{reply:?}");
    let start = text
        .find("Json([")
        .unwrap_or_else(|| panic!("a JSON body: {text}"))
        + "Json([".len();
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

/// The text member `name` of the JSON object `body`, not one of an object inside it.
fn member(body: &str, name: &str) -> Option<String> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(16_777_216).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let Ok(Node::Object(members)) = read_open_json_object(body.as_bytes(), limits) else {
        panic!("a JSON object: {body}");
    };
    members.into_iter().find_map(|(key, value)| match value {
        Node::Text(text) if key == name => Some(text),
        _ => None,
    })
}

/// A `ceyx.library_request` of `request` with the members `more`.
fn asked(request: &str, more: &str) -> String {
    format!(
        "{{\"contract\":\"ceyx.library_request\",\"contract_version\":\"1.0.0\",\
         \"request\":\"{request}\"{more}}}"
    )
}

/// Creates the shared folder `name` at the top as the administrator, and answers its `id` and
/// `identity`.
async fn create_folder(server: &Server, name: &str) -> (String, String) {
    let body = asked("create_folder", &format!(",\"name\":\"{name}\""));
    let reply = server
        .json(administrator(), "POST", "/api/v1/folders", &body)
        .await;
    let text = body_of(&reply);
    (
        member(&text, "id").unwrap(),
        member(&text, "identity").unwrap(),
    )
}

/// The CRC-32 of `bytes` (ISO 3309), as a ZIP file names it.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A ZIP file of `members`, each stored, as an export writes a dashboard file (EXP-7.1).
fn zip_of(members: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut file, mut central) = (Vec::new(), Vec::new());
    for (name, bytes) in members {
        let offset = u32::try_from(file.len()).unwrap();
        let (size, crc) = (u32::try_from(bytes.len()).unwrap(), crc32(bytes));
        let name_length = u16::try_from(name.len()).unwrap();
        let common = |out: &mut Vec<u8>| {
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0]);
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&name_length.to_le_bytes());
            out.extend_from_slice(&0_u16.to_le_bytes());
        };
        file.extend_from_slice(b"PK\x03\x04");
        common(&mut file);
        file.extend_from_slice(name.as_bytes());
        file.extend_from_slice(bytes);
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&[20, 3]);
        common(&mut central);
        central.extend_from_slice(&[0; 6]);
        central.extend_from_slice(&(0o100_644_u32 << 16).to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let (start, length) = (
        u32::try_from(file.len()).unwrap(),
        u32::try_from(central.len()).unwrap(),
    );
    let count = u16::try_from(members.len()).unwrap();
    file.extend_from_slice(&central);
    file.extend_from_slice(b"PK\x05\x06");
    file.extend_from_slice(&[0; 4]);
    file.extend_from_slice(&count.to_le_bytes());
    file.extend_from_slice(&count.to_le_bytes());
    file.extend_from_slice(&length.to_le_bytes());
    file.extend_from_slice(&start.to_le_bytes());
    file.extend_from_slice(&[0; 2]);
    file
}

/// The example dashboard of one tab, as a dashboard file.
fn dashboard_file() -> Vec<u8> {
    let dashboard = include_bytes!(
        "../../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json"
    );
    zip_of(&[("dashboard.json", dashboard)])
}

/// Imports the example dashboard into `folder` as the administrator, and answers the `id` and
/// the `identity` of its entry.
async fn import(server: &Server, folder: &str) -> (String, String) {
    let target = format!("/api/v1/entries?way=import&folder={folder}");
    let reply = server
        .ask(
            administrator(),
            "POST",
            &target,
            "application/zip",
            dashboard_file(),
        )
        .await;
    assert!(code_of(&reply).is_none(), "{reply:?}");
    let text = body_of(&reply);
    (
        member(&text, "id").unwrap(),
        member(&text, "identity").unwrap(),
    )
}
