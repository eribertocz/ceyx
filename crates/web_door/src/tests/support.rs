//! What the tests of the web door share: invented files, a configuration, a request that found
//! its route in the real table, and the reply of a door.

use std::fmt::Write as _;
use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use ceyx_configuration::brand::BrandColor;
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_http_server::{
    ContentCoding, ContentPolicy, FoundRoute, Handler, InboundRequest, Reply, ReplyBody,
    ReplyFuture, RequestBody, RequestHead, RouteFound, StaticFile, Status,
};
use ceyx_images::{Logo, clean_logo};
use uuid::Uuid;

use crate::{Application, Brand, InstallationValues, WebDoor, route_table};

/// The request identifier of every test.
const REQUEST_ID: Uuid = Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);

/// The name of the hashed script of the invented application.
pub(super) const SCRIPT_NAME: &str = "index-3f9a1c0b.js";

/// An invented logo for the light themes: a PNG of 64 × 64 pixels of one dark gray.
const LIGHT_LOGO_FILE: [u8; 99] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 64, 0, 0, 0, 64, 8, 0,
    0, 0, 0, 143, 2, 46, 2, 0, 0, 0, 42, 73, 68, 65, 84, 120, 218, 237, 204, 65, 17, 0, 0, 12, 2,
    32, 163, 216, 63, 165, 33, 246, 219, 65, 0, 210, 163, 8, 4, 2, 129, 64, 32, 16, 8, 4, 2, 129,
    64, 32, 248, 30, 12, 4, 15, 0, 31, 239, 50, 155, 131, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96,
    130,
];

/// An invented logo for the dark themes: the same of one light gray.
const DARK_LOGO_FILE: [u8; 99] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 64, 0, 0, 0, 64, 8, 0,
    0, 0, 0, 143, 2, 46, 2, 0, 0, 0, 42, 73, 68, 65, 84, 120, 218, 237, 204, 65, 17, 0, 0, 12, 2,
    32, 251, 167, 52, 138, 33, 246, 219, 65, 0, 210, 163, 8, 4, 2, 129, 64, 32, 16, 8, 4, 2, 129,
    64, 32, 248, 30, 12, 186, 218, 0, 211, 173, 58, 59, 147, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66,
    96, 130,
];

/// The invented logo of the light themes, written again (ADM-10.2).
pub(super) fn light_logo() -> Logo {
    clean_logo(&LIGHT_LOGO_FILE).unwrap()
}

/// The invented logo of the dark themes, written again (ADM-10.2).
pub(super) fn dark_logo() -> Logo {
    clean_logo(&DARK_LOGO_FILE).unwrap()
}

/// An invented brand color.
pub(super) fn brand_color() -> BrandColor {
    BrandColor::parse("#1f6feb").unwrap()
}

/// The 64 lowercase hexadecimal digits of the SHA-256 of `bytes`.
pub(super) fn identity_of(bytes: &[u8]) -> String {
    ceyx_crypto::sha256(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").unwrap();
            text
        })
}

/// The entry document of the invented application, with its two codings.
pub(super) fn entry_document() -> StaticFile {
    StaticFile {
        media_type: "text/html; charset=utf-8".to_owned(),
        policy: ContentPolicy::Application,
        bytes: b"<!doctype html><title>Ceyx</title>".to_vec(),
        compressed: vec![
            (ContentCoding::Brotli, b"entry in brotli".to_vec()),
            (ContentCoding::Gzip, b"entry in gzip".to_vec()),
        ],
    }
}

/// The hashed script of the invented application.
pub(super) fn script() -> StaticFile {
    StaticFile {
        media_type: "text/javascript; charset=utf-8".to_owned(),
        policy: ContentPolicy::File,
        bytes: b"export {};".to_vec(),
        compressed: vec![(ContentCoding::Gzip, b"script in gzip".to_vec())],
    }
}

/// The invented application: its entry document and one hashed script.
pub(super) fn application() -> Application {
    Application::new(entry_document(), [(SCRIPT_NAME.to_owned(), script())])
}

/// The minimal configuration of 0.4.0 followed by `more`, the lines of further tables.
pub(super) fn configuration(more: &str) -> Configuration {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
         signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
         [accipiter]\naddress = \"https://accipiter.example.com\"\n\n{more}"
    );
    read(&text, &Registry::installation_0_4_0()).unwrap()
}

/// The table `server` of an installation with a public address.
pub(super) const PUBLIC_SERVER: &str = "[server]\naddress = \"https://ceyx.example.com\"\n\
     tls_certificate = { file = \"/run/ceyx/certificate.pem\" }\n\
     tls_key = { file = \"/run/ceyx/key.pem\" }\n";

/// The table `server` of an installation in development mode (ADM-8.8).
pub(super) const DEVELOPMENT_SERVER: &str = "[server]\naddress = \"https://localhost:8443\"\n\
     development = true\n\
     tls_certificate = { file = \"/run/ceyx/certificate.pem\" }\n\
     tls_key = { file = \"/run/ceyx/key.pem\" }\n";

/// The values of the installation of the configuration `more` completes.
pub(super) fn values(more: &str) -> InstallationValues {
    InstallationValues::read(&configuration(more)).unwrap()
}

/// A door of the invented application with `brand`, for the configuration `more` completes.
pub(super) fn door(brand: Brand, more: &str) -> WebDoor {
    WebDoor::new(application(), brand, &values(more))
}

/// A door with no brand and a public address.
pub(super) fn plain_door() -> WebDoor {
    door(Brand::none(), PUBLIC_SERVER)
}

/// The request `method target` with `headers`, with the route it finds in the real table.
pub(super) fn request(method: &str, target: &str, headers: &[(&str, &str)]) -> InboundRequest {
    let table = route_table().unwrap();
    let path = target.split('?').next().unwrap();
    let route = match table.find(method, path) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        RouteFound::Screen => FoundRoute::Screen,
        RouteFound::NotFound => panic!("{method} {target} finds no route"),
    };
    InboundRequest {
        request_id: REQUEST_ID,
        head: RequestHead {
            method: method.to_owned(),
            target: target.to_owned(),
            headers: headers
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route,
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7)),
        body: RequestBody::from_bytes(Vec::new()),
    }
}

/// The reply of `handler` to `request`; the handlers of these tests never wait.
pub(super) fn reply_of(handler: &dyn Handler, request: InboundRequest) -> Reply {
    let mut future = handler.handle(request);
    match Pin::new(&mut future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(reply) => reply,
        Poll::Pending => panic!("the handler waits"),
    }
}

/// The reply of `door` to `GET target` with `headers`.
pub(super) fn get(door: &WebDoor, target: &str, headers: &[(&str, &str)]) -> Reply {
    reply_of(door, request("GET", target, headers))
}

/// A handler that keeps the names of the header lines of each request it receives and answers
/// 204.
#[derive(Debug, Default)]
pub(super) struct Recorder {
    /// The names of the header lines of each request, in order.
    seen: Mutex<Vec<Vec<String>>>,
}

impl Recorder {
    /// A recorder, shared with the door that calls it.
    pub(super) fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// The names of the header lines of each request received, in order.
    pub(super) fn seen(&self) -> Vec<Vec<String>> {
        self.seen.lock().unwrap().clone()
    }
}

impl Handler for Recorder {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        let names = request.head.headers.into_iter().map(|(name, _)| name);
        self.seen.lock().unwrap().push(names.collect());
        Box::pin(async { Reply::new(Status::NoContent, ReplyBody::Empty) })
    }
}
