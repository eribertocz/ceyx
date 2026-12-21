//! `ceyx.capabilities` and `GET /api/v1/capabilities` (CON-12.1, CON-12.3, CON-12.4, CON-12.5,
//! CON-12.9, CON-12.12, CON-29.6).

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    CapabilitiesAdministrationItem, CapabilitiesContractEntry, CapabilitiesContractEntryContract,
    CapabilitiesDocument, CapabilitiesMayItem, CapabilitiesRole, read_capabilities,
    write_capabilities,
};
use ceyx_http_server::{
    ContractMajor, FoundRoute, Handler, InboundRequest, Reply, ReplyBody, RequestBody, RequestHead,
    RouteFound, Status,
};
use ceyx_roles::Role;
use uuid::Uuid;

use super::document::{
    MOST_BYTES, MOST_COMMANDS, MOST_PANEL_TYPES, capabilities_bytes, capabilities_document,
};
use super::handler::made_document;
use super::held::HeldDocument;
use super::{CapabilitiesHandler, CapabilitiesValues, NeighborVersions, RoleFuture, RoleOfRequest};
use crate::route_table;

/// The example of the author in 0.2.0, as the specification publishes it.
const AUTHOR_EXAMPLE: &str =
    include_str!("../../../../contracts/examples/ceyx.capabilities/author_0_2_0.json");

/// 2026-12-14T10:00:00Z, the moment of the example.
const EXAMPLE_MOMENT: i128 = 1_797_242_400_000_000_000;

/// The table `language` of the example.
const EXAMPLE_LANGUAGE: &str = "[language]\ndefault = \"es\"\nlocale = \"es-BO\"\n";

/// The minimal configuration of 0.2.0 followed by `more`, the lines of further tables.
fn configuration(more: &str) -> Configuration {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n\
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n{more}"
    );
    read(&text, &Registry::installation_0_2_0()).unwrap()
}

/// The versions of the example.
fn versions() -> NeighborVersions {
    NeighborVersions {
        accipiter: "0.0.0".to_owned(),
        unicode: "16.0.0".to_owned(),
    }
}

/// The values of the configuration `more` completes.
fn values(more: &str) -> CapabilitiesValues {
    CapabilitiesValues::read(&configuration(more), versions()).unwrap()
}

/// The roles of the session of a request: always the same answer.
struct FixedRole(Result<Role, Failure>);

impl RoleOfRequest for FixedRole {
    fn role_of<'request>(&'request self, _head: &'request RequestHead) -> RoleFuture<'request> {
        Box::pin(std::future::ready(self.0))
    }
}

/// A handler for the configuration `more`, at the time of `clock`, whose sessions have `role`.
fn handler(
    more: &str,
    clock: &Arc<ManualClock>,
    role: Result<Role, Failure>,
) -> CapabilitiesHandler {
    CapabilitiesHandler::new(values(more), clock.clone(), Arc::new(FixedRole(role)))
}

/// The clock at the moment of the example.
fn example_clock() -> Arc<ManualClock> {
    Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        EXAMPLE_MOMENT,
    )))
}

/// `GET /api/v1/capabilities` with `headers`, in the contract major `major`.
fn request(headers: &[(&str, &str)], major: Option<ContractMajor>) -> InboundRequest {
    let table = route_table().unwrap();
    let route = match table.find("GET", "/api/v1/capabilities") {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        _ => panic!("no route of capabilities"),
    };
    InboundRequest {
        request_id: Uuid::from_u128(7),
        head: RequestHead {
            method: "GET".to_owned(),
            target: "/api/v1/capabilities".to_owned(),
            headers: headers
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route,
        contract_major: major,
        client_address: IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7)),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The reply of `handler` to `request`; the roles of these tests never wait.
fn reply_of(handler: &dyn Handler, request: InboundRequest) -> Reply {
    let mut future = handler.handle(request);
    match Pin::new(&mut future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(reply) => reply,
        Poll::Pending => panic!("the handler waits"),
    }
}

/// The document of `role` the handler of `more` holds at `now`.
fn expected(more: &str, role: Role, now: WallTime) -> HeldDocument {
    made_document(&values(more), role, ContractMajor::NEWEST, now).unwrap()
}

/// The answer 200 of `held`.
fn served(held: &HeldDocument) -> Reply {
    Reply::new(Status::Ok, ReplyBody::Json(held.bytes.clone())).with_identity(held.identity.clone())
}

/// The document `bytes`, read strictly with the schema of `ceyx.capabilities` of 0.2.0.
fn read_strictly(bytes: &[u8]) -> CapabilitiesDocument {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_048_576).unwrap(),
        depth: MaxDepth::new(16).unwrap(),
    };
    let document = read_document(
        bytes,
        ContractName::from_name("ceyx.capabilities").unwrap(),
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits,
        &ceyx_text::normalization::is_nfc,
    )
    .unwrap();
    read_capabilities(&document).unwrap()
}

/// The names of `may` of `role` in 0.3.0 (CON-12.12, ROL-2.5).
fn may_of_0_3_0(role: Role) -> Vec<&'static str> {
    let reader = ["own_activity", "view", "favorites"];
    let author = [
        "create",
        "organize",
        "delete",
        "endorse",
        "folders",
        "grant",
        "personal_folder",
    ];
    let administrator = ["library_admin", "activity", "people", "operate"];
    match role {
        Role::Reader => reader.to_vec(),
        Role::Author => [reader.as_slice(), &author].concat(),
        Role::Administrator => [reader.as_slice(), &author, &administrator].concat(),
    }
}

/// The contracts the door of 0.3.0 sends or receives (CON-12.12, CON-27).
const CONTRACTS_OF_0_3_0: [&str; 19] = [
    "ceyx.access_preview",
    "ceyx.activity_record",
    "ceyx.activity_verification",
    "ceyx.admin_person",
    "ceyx.admin_personal_folder",
    "ceyx.capabilities",
    "ceyx.design_tokens",
    "ceyx.entry",
    "ceyx.error",
    "ceyx.event",
    "ceyx.folder",
    "ceyx.health",
    "ceyx.installation",
    "ceyx.library_request",
    "ceyx.page",
    "ceyx.person",
    "ceyx.person_change",
    "ceyx.sessions",
    "ceyx.sign_out",
];

/// `example` with the fields of 0.3.0 for `role`: `may`, `administration` and `contracts`
/// (CON-12.12).
fn as_of_0_3_0(mut example: CapabilitiesDocument, role: Role) -> CapabilitiesDocument {
    example.may = may_of_0_3_0(role)
        .into_iter()
        .map(|name| CapabilitiesMayItem::from_text(name).unwrap())
        .collect();
    example.administration = (role == Role::Administrator).then(|| {
        ["folders", "people", "library", "activity", "health"]
            .into_iter()
            .map(|name| CapabilitiesAdministrationItem::from_text(name).unwrap())
            .collect()
    });
    example.contracts = CONTRACTS_OF_0_3_0
        .into_iter()
        .map(|name| CapabilitiesContractEntry {
            contract: CapabilitiesContractEntryContract::from_text(name).unwrap(),
            major: SafeInteger::new(1).unwrap(),
            stops: None,
        })
        .collect();
    example
}

#[test]
fn con_12_5_con_12_1_the_document_of_an_author_is_the_published_example_in_0_3_0() {
    let clock = example_clock();
    let now = clock.wall_time();
    let held = expected(EXAMPLE_LANGUAGE, Role::Author, now);
    let reply = reply_of(
        &handler(EXAMPLE_LANGUAGE, &clock, Ok(Role::Author)),
        request(&[("Ceyx-Request", "auto")], None),
    );
    assert_eq!(reply, served(&held));
    let ours = read_strictly(&held.bytes);
    assert_eq!(ours.keep_until.as_str(), "2026-12-14T10:05:00.000Z");
    let mut example = as_of_0_3_0(read_strictly(AUTHOR_EXAMPLE.as_bytes()), Role::Author);
    example.keep_until = ours.keep_until.clone();
    example.ceyx_version = ours.ceyx_version.clone();
    assert_eq!(canonical_bytes(&write_capabilities(&example)), held.bytes);
    assert!(ours.administration.is_none());
    let text = String::from_utf8(held.bytes).unwrap();
    for absent in ["\"operations\"", "\"in_matrix\"", "\"scopes\"", "\"host\""] {
        assert!(!text.contains(absent), "{absent}");
    }
}

#[test]
fn con_12_5_the_document_is_written_in_the_major_the_client_speaks_with_its_role() {
    let clock = example_clock();
    let now = clock.wall_time();
    for (role, written) in [
        (Role::Reader, CapabilitiesRole::Reader),
        (Role::Author, CapabilitiesRole::Author),
        (Role::Administrator, CapabilitiesRole::Administrator),
    ] {
        let reply = reply_of(
            &handler("", &clock, Ok(role)),
            request(&[], Some(ContractMajor::One)),
        );
        let held = expected("", role, now);
        assert_eq!(reply, served(&held));
        let document = read_strictly(&held.bytes);
        assert_eq!(document.role, written);
        assert_eq!(document.contract_version, "1.0.0");
        assert_eq!(
            document.ceyx_version,
            ceyx_http_server::CURRENT_VERSION.to_string()
        );
    }
}

#[test]
fn con_12_1_a_request_without_a_valid_session_gets_the_failure_of_its_check() {
    let failure = Failure::new(ErrorCode::SIGN_REQUIRED);
    let reply = reply_of(
        &handler("", &example_clock(), Err(failure)),
        request(&[], None),
    );
    assert_eq!(reply, Reply::failure(failure));
}

#[test]
fn con_12_3_the_document_is_kept_until_its_keep_until_then_made_again() {
    let clock = example_clock();
    let start = clock.wall_time();
    let door = handler("", &clock, Ok(Role::Reader));
    let first = expected("", Role::Reader, start);
    assert_eq!(
        read_strictly(&first.bytes).keep_until.as_str(),
        "2026-12-14T10:05:00.000Z"
    );
    assert_eq!(reply_of(&door, request(&[], None)), served(&first));
    clock.advance(Duration::from_secs(299));
    assert_eq!(reply_of(&door, request(&[], None)), served(&first));
    clock.advance(Duration::from_secs(1));
    let second = expected("", Role::Reader, clock.wall_time());
    assert_ne!(second.identity, first.identity);
    assert_eq!(reply_of(&door, request(&[], None)), served(&second));
    assert_eq!(
        read_strictly(&second.bytes).keep_until.as_str(),
        "2026-12-14T10:10:00.000Z"
    );
    let short = "[limits]\ncapabilities_keep = \"1m\"\n";
    let held = expected(short, Role::Reader, start);
    assert_eq!(
        read_strictly(&held.bytes).keep_until.as_str(),
        "2026-12-14T10:01:00.000Z"
    );
}

#[test]
fn con_12_3_the_document_holds_no_address_of_another_system_and_no_person() {
    let held = expected(
        EXAMPLE_LANGUAGE,
        Role::Administrator,
        example_clock().wall_time(),
    );
    let text = String::from_utf8(held.bytes).unwrap();
    for absent in [
        "accipiter.example.com",
        "id.example.com",
        "http",
        "@",
        "/srv/ceyx",
    ] {
        assert!(!text.contains(absent), "{absent}");
    }
    assert!(held.identity.as_str().starts_with("sha256:"));
}

#[test]
fn con_12_4_what_the_document_lists_is_exactly_what_the_server_of_0_3_0_accepts() {
    let now = example_clock().wall_time();
    for role in Role::ALL {
        let document = read_strictly(&expected("", role, now).bytes);
        let names: Vec<&str> = document.may.iter().map(|item| item.as_str()).collect();
        assert_eq!(names, may_of_0_3_0(role), "{role:?}");
        for name in names {
            let action = ceyx_roles::Action::from_name(name).unwrap();
            assert!(action.exists() && action.allowed_to(role), "{name}");
        }
        assert!(document.panel_types.is_empty());
        assert!(document.operators.is_empty());
        assert!(document.commands.is_empty());
        assert!(document.export_formats.is_empty());
        assert!(document.link_hosts.is_empty());
        assert!(document.limits.contracts.is_empty());
        assert!(document.limits.r#use.is_empty());
        assert!(document.limits.accipiter.is_empty());
        assert!(document.accipiter.functions.is_empty());
    }
}

#[test]
fn con_12_9_a_document_over_its_limits_is_never_written() {
    assert_eq!(
        (MOST_BYTES, MOST_COMMANDS, MOST_PANEL_TYPES),
        (1_048_576, 200, 100)
    );
    let instant = ceyx_contracts::generated::Instant::parse("2026-12-14T10:05:00.000Z").unwrap();
    let document =
        capabilities_document(&values(""), Role::Author, ContractMajor::One, instant).unwrap();
    let with = |change: &dyn Fn(&mut CapabilitiesDocument)| {
        let mut changed = document.clone();
        change(&mut changed);
        capabilities_bytes(&changed)
    };
    assert!(with(&|document| document.commands = vec!["c".to_owned(); 200]).is_ok());
    assert!(with(&|document| document.panel_types = vec!["t".to_owned(); 100]).is_ok());
    let internal = Err(Failure::internal());
    assert_eq!(
        with(&|document| document.commands = vec!["c".to_owned(); 201]),
        internal
    );
    assert_eq!(
        with(&|document| document.panel_types = vec!["t".to_owned(); 101]),
        internal
    );
    let large = "a".repeat(MOST_BYTES);
    assert_eq!(
        with(&|document| document.typefaces = vec![large.clone()]),
        internal
    );
}

#[test]
fn con_12_5_a_version_of_a_neighbor_not_in_the_form_of_the_contract_is_refused() {
    for accipiter in ["08.0.0", "0.8", "0.8.0.1", "v0.8.0", ""] {
        let versions = NeighborVersions {
            accipiter: accipiter.to_owned(),
            unicode: "16.0.0".to_owned(),
        };
        assert_eq!(
            CapabilitiesValues::read(&configuration(""), versions),
            Err(Failure::internal()),
            "{accipiter}"
        );
    }
}

#[test]
fn con_29_6_capabilities_asked_again_with_its_etag_answer_304_with_no_body() {
    let clock = example_clock();
    let door = handler("", &clock, Ok(Role::Author));
    let held = expected("", Role::Author, clock.wall_time());
    let tag = format!("\"{}\"", held.identity.as_str());
    assert_eq!(reply_of(&door, request(&[], None)), served(&held));
    let not_modified =
        Reply::new(Status::NotModified, ReplyBody::Empty).with_identity(held.identity.clone());
    for value in [tag.clone(), format!("\"sha256:00\", {tag}")] {
        let headers = [("If-None-Match", value.as_str())];
        assert_eq!(
            reply_of(&door, request(&headers, None)),
            not_modified,
            "{value}"
        );
    }
    let lower = [("if-none-match", tag.as_str())];
    assert_eq!(reply_of(&door, request(&lower, None)), not_modified);
    let bare = held.identity.as_str().to_owned();
    for value in ["\"sha256:00\"".to_owned(), bare, format!("W/{tag}")] {
        let headers = [("If-None-Match", value.as_str())];
        assert_eq!(
            reply_of(&door, request(&headers, None)),
            served(&held),
            "{value}"
        );
    }
    clock.advance(Duration::from_mins(5));
    let renewed = expected("", Role::Author, clock.wall_time());
    let headers = [("If-None-Match", tag.as_str())];
    assert_eq!(reply_of(&door, request(&headers, None)), served(&renewed));
}

#[test]
fn con_12_12_the_document_of_0_3_0_holds_may_administration_and_contracts_of_each_role() {
    let now = example_clock().wall_time();
    let mut example = read_strictly(AUTHOR_EXAMPLE.as_bytes());
    assert_eq!(example.ceyx_version, "0.2.0");
    assert_eq!(example.accipiter.version, "0.0.0");
    for (role, written) in [
        (Role::Reader, CapabilitiesRole::Reader),
        (Role::Author, CapabilitiesRole::Author),
        (Role::Administrator, CapabilitiesRole::Administrator),
    ] {
        let held = expected(EXAMPLE_LANGUAGE, role, now);
        let ours = read_strictly(&held.bytes);
        assert_eq!(ours.keep_until.as_str(), "2026-12-14T10:05:00.000Z");
        example.role = written;
        example.keep_until = ours.keep_until.clone();
        let wanted = as_of_0_3_0(example.clone(), role);
        assert_eq!(canonical_bytes(&write_capabilities(&wanted)), held.bytes);
    }
}
