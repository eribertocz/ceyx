//! Which requests are an import for the metric of ADM-6.11 (REL-4.9): each one with valid
//! parameters, whatever its outcome.

use std::sync::{Arc, Mutex};

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_http_server::Handler;
use ceyx_telemetry::{Metrics, OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender};

use super::{
    LibraryPerson, LibraryRoutes, START_NANOSECONDS, Server, administrator, asked, code_of,
    create_folder, dashboard_file, kept, request, someone,
};
use ceyx_roles::Role;

/// A destination that keeps the bodies it receives.
#[derive(Default)]
struct Destination(Mutex<Vec<u8>>);

impl OtlpSender for Destination {
    fn send(&self, _: String, body: Vec<u8>) -> OtlpSendFuture {
        self.0.lock().unwrap().extend(body);
        Box::pin(std::future::ready(Ok(200)))
    }
}

/// An export of metrics, and where they go.
fn counting() -> (OtlpExport, Arc<Destination>) {
    let destination = Arc::new(Destination::default());
    let export = OtlpExport::start(
        Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        ))),
        Arc::new(ScriptedRandomness::new(Vec::new())),
        Arc::clone(&destination) as Arc<dyn OtlpSender>,
        OtlpDestinations {
            metrics: Some("https://collector.test".to_owned()),
            ..OtlpDestinations::default()
        },
        "0.4.0",
    )
    .unwrap();
    (export, destination)
}

/// The point of a counter of `value` whose one label is `outcome`, as it is sent.
fn point(value: u64, outcome: &str) -> Vec<u8> {
    let length = u8::try_from(outcome.len()).unwrap();
    let mut bytes = vec![0x31];
    bytes.extend(value.to_le_bytes());
    bytes.extend([0x3a, length + 13, 0x0a, 7]);
    bytes.extend(b"outcome");
    bytes.extend([0x12, length + 2, 0x0a, length]);
    bytes.extend(outcome.as_bytes());
    bytes
}

/// The code answered to `POST target` with `body` of `content_type`, asked by `person` and
/// counted in `metrics`.
async fn posted(
    server: &Server,
    metrics: &'static Metrics,
    person: LibraryPerson,
    target: &str,
    (content_type, body): (&str, Vec<u8>),
) -> Option<String> {
    let index = server.index;
    index.rebuild(server.store, server.forms).await.unwrap();
    let routes = LibraryRoutes {
        metrics,
        ..server.routes(person)
    };
    code_of(
        &routes
            .handle(request("POST", target, content_type, body))
            .await,
    )
}

#[tokio::test]
async fn rel_4_9_an_import_is_each_request_with_valid_parameters() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (export, destination) = counting();
    let metrics: &'static Metrics = kept(export.metrics());
    let import = format!("/api/v1/entries?way=import&folder={folder}");
    let zip = |file: Vec<u8>| ("application/zip", file);
    let author = someone("eva", Role::Author, &["bi-readers"]);
    for (person, file, code) in [
        (administrator(), dashboard_file(), None),
        (
            administrator(),
            b"no archive".to_vec(),
            Some("CYX_EXP_IMPORT_INVALID"),
        ),
        (author, dashboard_file(), Some("CYX_LIB_NOT_FOUND")),
    ] {
        let answered = posted(&server, metrics, person, &import, zip(file)).await;
        assert_eq!(answered.as_deref(), code);
    }
    // Parameters that are not valid, and a request that asks for no import.
    let invalid = [
        format!("{import}&unknown=1"),
        "/api/v1/entries?way=copy".to_owned(),
        "/api/v1/entries?way=import&folder=not%20an%20id".to_owned(),
    ];
    for target in invalid {
        let file = zip(dashboard_file());
        let answered = posted(&server, metrics, administrator(), &target, file).await;
        assert_eq!(answered.as_deref(), Some("CYX_HTTP_PARAMETER_INVALID"));
    }
    let create = asked("create_dashboard", ",\"way\":\"empty\"").into_bytes();
    let body = ("application/json", create);
    let answered = posted(&server, metrics, administrator(), "/api/v1/entries", body).await;
    assert!(answered.is_some());
    export.stop().await;
    let sent = destination.0.lock().unwrap();
    let times = |bytes: &[u8]| {
        sent.windows(bytes.len())
            .filter(|window| *window == bytes)
            .count()
    };
    for outcome in ["ok", "invalid_document", "not_found"] {
        assert_eq!(times(&point(1, outcome)), 1, "{outcome}");
    }
    assert_eq!(times(b"\x0a\x07outcome"), 3, "no other outcome");
}
