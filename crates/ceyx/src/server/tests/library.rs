//! The library and Administration served by the server state `ceyx serve` builds (CON-26.7,
//! CON-27.1, CON-67.1): a person signs in, creates a folder and lists it at once; Health answers
//! what the server observes; and a second server of the same store starts from its snapshot or
//! from storage, and both know each other (STO-5.5, STO-5.16, STO-7.5).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ceyx_accipiter_client::Accipiter;
use ceyx_clock_and_randomness::ManualClock;
use ceyx_contracts::generated::HealthStorageState;
use ceyx_http_server::{FoundRoute, Handler, InboundRequest, RequestBody, RequestHead, RouteFound};
use ceyx_index::snapshot::Readiness;
use ceyx_web_door::admin::HealthPorts;
use ceyx_web_door::route_table;
use uuid::Uuid;

use super::accipiter::silent;
use super::door::{door_with, get, json_body, signed_in};
use super::{ProvedStore, folder};
use crate::server::door::CountedDoor;
use crate::server::handlers::ServerPorts;
use crate::server::rounds::follow_feeds;
use crate::server::shared::Shared;
use crate::server::turns::turns_once;

/// The table that makes the person of the tests an administrator.
pub(in crate::server) const ADMINISTRATORS: &str = "\n[roles]\nadministrators = [\"bi-authors\"]\n";

/// A server of the tests: its door, its state and its clock.
pub(in crate::server) struct Running {
    /// The door.
    pub(in crate::server) door: CountedDoor,
    /// The state it shares.
    pub(in crate::server) shared: &'static Shared,
    /// Its clock.
    pub(in crate::server) clock: Arc<ManualClock>,
}

impl Running {
    /// Lets one complete round of the feeds pass.
    pub(in crate::server) async fn round(&self) {
        let before = self.shared.last_complete_round();
        self.clock.advance(Duration::from_secs(2));
        while self.shared.last_complete_round() == before {
            tokio::task::yield_now().await;
        }
    }

    /// The JSON body of the answer to `request`.
    pub(in crate::server) async fn json(&self, request: InboundRequest) -> String {
        let reply = format!("{:?}", self.door.handle(request).await);
        assert!(reply.contains("body: Json("), "{reply}");
        json_body(&reply)
    }
}

/// A server of the store in `folder`, its configuration ending with `tables`, and the session
/// cookie of a person who signed in when `signs_in`.
pub(super) fn server(folder: &Path, tables: &str, signs_in: bool) -> (Running, String) {
    server_on(folder, tables, signs_in, |opened, _| opened)
}

/// The server of [`server`] on the store `faulty` makes of the one in `folder`, with its clock.
pub(super) fn server_on(
    folder: &Path,
    tables: &str,
    signs_in: bool,
    faulty: impl FnOnce(ProvedStore, &Arc<ManualClock>) -> ProvedStore,
) -> (Running, String) {
    server_with(folder, tables, signs_in, (silent(), faulty))
}

/// The server of [`server_on`] with an Accipiter too.
pub(in crate::server) fn server_with(
    folder: &Path,
    tables: &str,
    signs_in: bool,
    (accipiter, faulty): (
        Arc<dyn Accipiter>,
        impl FnOnce(ProvedStore, &Arc<ManualClock>) -> ProvedStore,
    ),
) -> (Running, String) {
    let (door, shared, script, clock) = door_with(folder, tables, accipiter, faulty);
    let cookie = if signs_in {
        signed_in(&door, shared, &script)
    } else {
        String::new()
    };
    (
        Running {
            door,
            shared,
            clock,
        },
        cookie,
    )
}

/// Runs `future` to its end on a runtime of its own.
pub(in crate::server) fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

/// The request `POST target` of the person of `cookie` with the body `body`.
pub(in crate::server) fn post(target: &str, cookie: &str, body: &str) -> InboundRequest {
    let table = route_table().unwrap();
    let RouteFound::Route(route) = table.find("POST", target) else {
        panic!("POST {target} finds no route");
    };
    let headers = [
        ("Cookie", cookie),
        ("Ceyx-Request", "act"),
        ("Content-Type", "application/json"),
    ];
    InboundRequest {
        request_id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0003),
        head: RequestHead {
            method: "POST".to_owned(),
            target: target.to_owned(),
            headers: headers
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route: FoundRoute::Route(route.clone()),
        contract_major: None,
        client_address: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(body.as_bytes().to_vec()),
    }
}

/// The request that creates the folder `name` at the top.
pub(in crate::server) fn new_folder(cookie: &str, name: &str) -> InboundRequest {
    let body = format!(
        "{{\"contract\":\"ceyx.library_request\",\"contract_version\":\"1.0.0\",\
         \"request\":\"create_folder\",\"name\":\"{name}\"}}"
    );
    post("/api/v1/folders", cookie, &body)
}

/// The headers of a request that is no act, of the person of `cookie`.
pub(super) fn asking(cookie: &str) -> [(&str, &str); 2] {
    [("Cookie", cookie), ("Ceyx-Request", "auto")]
}

#[test]
fn con_26_7_a_folder_created_through_the_server_is_listed_at_once() {
    let (server, cookie) = server(&folder("library-folder"), ADMINISTRATORS, true);
    block_on(async {
        let behind = server.door.handle(get("/api/v1/folders", &asking(&cookie)));
        let behind = format!("{:?}", behind.await);
        assert!(behind.contains("CYX_STO_INDEX_BEHIND"), "{behind}");
        tokio::spawn(follow_feeds(server.shared, false));
        server.round().await;
        let created = server.json(new_folder(&cookie, "Sales")).await;
        assert!(created.contains("\"name\":\"Sales\""), "{created}");
        let listed = server.json(get("/api/v1/folders", &asking(&cookie))).await;
        assert!(listed.contains("\"name\":\"Sales\""), "{listed}");
    });
}

#[test]
fn con_67_5_health_answers_what_the_server_observes() {
    let folder = folder("library-health");
    let (first, cookie) = server(&folder, ADMINISTRATORS, true);
    block_on(async {
        tokio::spawn(follow_feeds(first.shared, false));
        first.round().await;
        let health = first
            .json(get("/api/v1/admin/health", &asking(&cookie)))
            .await;
        for part in [
            "\"configurations_differ\":false",
            "\"damage\":[]",
            "\"feeds_lag_seconds\":0",
            "\"read_only\":false",
            "\"requests_per_minute\":300,\"servers_alive\":1",
            "\"state\":\"writable\"",
            "\"version\":\"0.5.0\"",
        ] {
            assert!(health.contains(part), "{part}: {health}");
        }
        assert!(!health.contains("\"damaged\""), "{health}");
    });
}

#[test]
fn adm_2_4_two_servers_alive_with_other_configurations_differ_in_health() {
    let folder = folder("library-two-servers");
    let (first, cookie) = server(&folder, ADMINISTRATORS, true);
    let other = format!("{ADMINISTRATORS}\n[limits]\nrequests_per_minute = 301\n");
    let (second, _) = server(&folder, &other, false);
    second.clock.advance(Duration::from_mins(5));
    block_on(async {
        tokio::spawn(follow_feeds(first.shared, false));
        tokio::spawn(follow_feeds(second.shared, false));
        second.round().await;
        first.round().await;
        first.round().await;
        let health = first
            .json(get("/api/v1/admin/health", &asking(&cookie)))
            .await;
        assert!(
            health.contains("\"configurations_differ\":true"),
            "{health}"
        );
        assert!(health.contains("\"servers_alive\":2"), "{health}");
        let sessions = second.shared.index.of_sid("provider-session-1").unwrap();
        assert_eq!(sessions.len(), 1, "a session of storage is live");
        assert!(health.contains(second.shared.server.as_str()), "{health}");
    });
}

#[test]
fn sto_5_16_sto_5_5_a_server_starts_from_storage_then_another_from_its_snapshot() {
    let folder = folder("library-starts");
    let (first, cookie) = server(&folder, ADMINISTRATORS, true);
    block_on(async {
        tokio::spawn(follow_feeds(first.shared, false));
        first.round().await;
        let _ = first.json(new_folder(&cookie, "Sales")).await;
        first.round().await;
        turns_once(first.shared).await;
        let _ = first.json(new_folder(&cookie, "Finance")).await;
    });
    let (second, _) = server(&folder, ADMINISTRATORS, false);
    block_on(async {
        assert_ne!(
            second.shared.library.start.readiness(),
            Ok(Readiness::Ready)
        );
        tokio::spawn(follow_feeds(second.shared, false));
        second.round().await;
        assert_eq!(
            second.shared.library.start.readiness(),
            Ok(Readiness::Ready)
        );
        let ports = ServerPorts(second.shared);
        let view = second.shared.library.index.folder_view(&ports).unwrap();
        let mut names: Vec<&str> = view.folders().map(|held| held.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["Finance", "Sales"]);
        let sessions = second.shared.index.of_sid("provider-session-1").unwrap();
        assert_eq!(sessions.len(), 1, "the session of the snapshot is live");
    });
}

#[test]
fn con_67_5_health_before_the_first_round_names_this_server_and_a_store_that_does_not_answer() {
    let folder = folder("library-health-first");
    let (first, _) = server(&folder, ADMINISTRATORS, false);
    block_on(async {
        let ports = ServerPorts(first.shared);
        let observed = ports.observed().await.unwrap();
        assert_eq!(observed.servers.len(), 1);
        assert_eq!(observed.storage.0, HealthStorageState::Writable);
        assert_eq!(observed.servers[0].version, "0.5.0");
        // A file where the store keeps a folder: what is under it cannot be read.
        let registry = folder.join("store").join("registry");
        std::fs::remove_dir_all(&registry).unwrap();
        std::fs::write(&registry, "no folder").unwrap();
        let observed = ports.observed().await.unwrap();
        assert_eq!(observed.storage.0, HealthStorageState::Unreachable);
    });
}

#[test]
fn rol_7_1_a_person_ends_a_session_of_theirs_through_the_server() {
    let (server, cookie) = server(&folder("library-end-session"), ADMINISTRATORS, true);
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        server.round().await;
        let sessions = server
            .json(get("/api/v1/me/sessions", &asking(&cookie)))
            .await;
        let start = sessions.find("\"handle\":\"").unwrap() + 10;
        let id = sessions[start..].split('"').next().unwrap();
        let mut request = post("/api/v1/folders", &cookie, "");
        let target = format!("/api/v1/me/sessions/{id}");
        let table = route_table().unwrap();
        let RouteFound::Route(route) = table.find("DELETE", &target) else {
            panic!("DELETE {target} finds no route");
        };
        request.route = FoundRoute::Route(route.clone());
        request.head.method = "DELETE".to_owned();
        request.head.target = target;
        let _ = server.door.handle(request).await;
        let left = server.shared.index.of_sid("provider-session-1").unwrap();
        assert_eq!(left, [], "the session ended");
    });
}

#[test]
fn sto_5_2_a_first_import_without_a_folder_is_listed_with_no_round_between() {
    let (server, cookie) = server(&folder("library-first-import"), ADMINISTRATORS, true);
    let request = import_request(&cookie, "");
    block_on(async {
        tokio::spawn(follow_feeds(server.shared, false));
        server.round().await;
        let imported = server.json(request).await;
        let id = imported.find("\"id\":\"e_").unwrap() + 6;
        let id = imported[id..].split('"').next().unwrap();
        let listed = server.json(get("/api/v1/entries", &asking(&cookie))).await;
        assert!(listed.contains(id), "{listed}");
    });
}

/// The request that imports the example dashboard, its address ending with `more`.
pub(super) fn import_request(cookie: &str, more: &str) -> InboundRequest {
    let mut request = post("/api/v1/entries", cookie, "");
    request.head.target = format!("/api/v1/entries?way=import{more}");
    request.head.headers.pop();
    let media_type = (String::from("Content-Type"), b"application/zip".to_vec());
    request.head.headers.push(media_type);
    let dashboard = include_bytes!(
        "../../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json"
    );
    request.body = RequestBody::from_bytes(stored_zip("dashboard.json", dashboard));
    request
}

/// The CRC-32 of `bytes` (ISO 3309), as a ZIP file names it.
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(0xffff_ffff_u32, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xedb8_8320 * (crc & 1))
        })
    })
}

/// A ZIP file of the one member `name` holding `bytes`, stored (EXP-7.1).
fn stored_zip(name: &str, bytes: &[u8]) -> Vec<u8> {
    let size = u32::try_from(bytes.len()).unwrap().to_le_bytes();
    let mut common = vec![20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0];
    common.extend_from_slice(&crc32(bytes).to_le_bytes());
    common.extend_from_slice(&size);
    common.extend_from_slice(&size);
    common.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
    common.extend_from_slice(&[0, 0]);
    let mut file = [b"PK\x03\x04", &common[..], name.as_bytes(), bytes].concat();
    let start = u32::try_from(file.len()).unwrap().to_le_bytes();
    let mode = (0o100_644_u32 << 16).to_le_bytes();
    let central = [
        &b"PK\x01\x02\x14\x03"[..],
        &common,
        &[0; 6],
        &mode,
        &[0; 4],
        name.as_bytes(),
    ]
    .concat();
    let length = u32::try_from(central.len()).unwrap().to_le_bytes();
    file.extend_from_slice(&central);
    file.extend_from_slice(
        &[
            b"PK\x05\x06\0\0\0\0\x01\0\x01\0",
            &length[..],
            &start,
            &[0; 2],
        ]
        .concat(),
    );
    file
}
