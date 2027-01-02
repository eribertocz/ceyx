//! A person signs in through the door `ceyx serve` builds, then asks for the capabilities and
//! the event stream: the cookies of ADM-8.5 (administration test case 24) and the bodies the
//! HTTP server compresses or not (test case 29, at the level of the door; its static file in
//! `application.rs`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;
use std::sync::{Arc, Mutex};

use ceyx_accipiter_client::Accipiter;
use ceyx_clock_and_randomness::{ManualClock, Randomness, ScriptedRandomness, WallTime};
use ceyx_http_server::{
    FoundRoute, Handler, InboundRequest, Reply, RequestBody, RequestHead, RouteFound,
};
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use ceyx_web_door::route_table;
use uuid::Uuid;

use ceyx_configuration::{Registry, read, read_secrets};

use super::accipiter::silent;
use super::{
    ISSUER, ProvedStore, built, built_with, configuration_text, folder, folder_store, free_port,
};
use crate::server::door::{CountedDoor, web_door};
use crate::server::shared::Shared;

/// The invented issuer of the ID token below.
pub(super) const TOKEN_ISSUER: &str = "https://id.example.com";

/// The `x` of the public key that signed the token below (RFC 8037, appendix A.1).
const KEY_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// The `state` of the first attempt: the base64url of 32 bytes 0x11.
const STATE: &str = "ERERERERERERERERERERERERERERERERERERERERERE";

/// The cookie of the first attempt: 32 bytes 0x44.
const ATTEMPT_COOKIE: &str = "4444444444444444444444444444444444444444444444444444444444444444";

/// An invented ID token for the first attempt, signed with the key of RFC 8037: issuer
/// [`TOKEN_ISSUER`], audience `ceyx`, `sub` `person-0001`, the `nonce` of 32 bytes 0x22, group
/// `bi-authors`, `sid` `provider-session-1`, valid at [`NOW_SECONDS`].
const ID_TOKEN: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2lkLmV4YW1wbGUu\
Y29tIiwic3ViIjoicGVyc29uLTAwMDEiLCJhdWQiOlsiY2V5eCJdLCJleHAiOjE4MDAwMDAzMDAsImlhdCI6MTc5OTk5\
OTk5MCwibm9uY2UiOiJJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJaUlpSWlJIiwibmFtZSI6IkFk\
YSBFeGFtcGxlIiwiZ3JvdXBzIjpbImJpLWF1dGhvcnMiXSwic2lkIjoicHJvdmlkZXItc2Vzc2lvbi0xIn0.dKocXGW_y\
8TEYuJPkQbE99VBmiNfcNJmsl-4vSCifnl6zvHyMRlOKyIAitMhbtbieKE80ibeJ5rARoBtJbdzBQ";

/// The instant the token is made for, in seconds since 1970.
const NOW_SECONDS: i128 = 1_800_000_000;

/// A provider that answers discovery, the keys and the token endpoint of [`TOKEN_ISSUER`].
struct Provider(Mutex<BTreeMap<String, String>>);

impl Provider {
    /// The provider whose token endpoint answers [`ID_TOKEN`].
    fn new() -> Self {
        let answers = [
            (
                format!("{TOKEN_ISSUER}/.well-known/openid-configuration"),
                format!(
                    "{{\"issuer\":\"{TOKEN_ISSUER}\",\"authorization_endpoint\":\
                     \"{TOKEN_ISSUER}/authorize\",\"token_endpoint\":\"{TOKEN_ISSUER}/token\",\
                     \"jwks_uri\":\"{TOKEN_ISSUER}/keys\"}}"
                ),
            ),
            (
                format!("{TOKEN_ISSUER}/keys"),
                format!(
                    "{{\"keys\":[{{\"kty\":\"OKP\",\"crv\":\"Ed25519\",\"kid\":\"key-1\",\
                     \"x\":\"{KEY_X}\"}}]}}"
                ),
            ),
            (
                format!("{TOKEN_ISSUER}/token"),
                format!(
                    "{{\"token_type\":\"Bearer\",\"access_token\":\"invented-access-token\",\
                     \"expires_in\":300,\"id_token\":\"{ID_TOKEN}\"}}"
                ),
            ),
        ];
        Self(Mutex::new(answers.into_iter().collect()))
    }
}

impl ProviderCalls for Provider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let address = request.address.split('?').next().unwrap().to_owned();
        let body = self.0.lock().unwrap().get(&address).cloned();
        Box::pin(async move {
            Ok(Ok(ProviderReply {
                status: if body.is_some() { 200 } else { 404 },
                body: body.unwrap_or_default().into_bytes(),
            }))
        })
    }
}

/// The bytes the requests draw: 32 bytes 0x11 (the `state`), 0x22 (the `nonce`), 0x33 (the
/// verifier), 0x44 (the attempt cookie), then varied bytes.
fn script() -> Vec<u8> {
    let first = [0x11, 0x22, 0x33, 0x44]
        .into_iter()
        .flat_map(|byte| [byte; 32]);
    let varied = (0..200_000_u32)
        .map(|index| u8::try_from((index * 7 + index / 251) % 251).unwrap_or_default());
    first.chain(varied).collect()
}

/// The request `GET target` with `headers`, with the route or the screen it finds in the real
/// table.
pub(super) fn get(target: &str, headers: &[(&str, &str)]) -> InboundRequest {
    let table = route_table().unwrap();
    let path = target.split('?').next().unwrap();
    let route = match table.find("GET", path) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        RouteFound::Screen => FoundRoute::Screen,
        RouteFound::NotFound => panic!("GET {target} finds no route"),
    };
    InboundRequest {
        request_id: Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0002),
        head: RequestHead {
            method: "GET".to_owned(),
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

/// The door of a server whose issuer is [`TOKEN_ISSUER`] and whose `bi-authors` are authors.
pub(super) fn door(name: &str) -> (CountedDoor, &'static Shared, Vec<u8>) {
    let folder = folder(name);
    let (door, shared, script, _) = door_in(&folder, "\n[roles]\nauthors = [\"bi-authors\"]\n");
    (door, shared, script)
}

/// The door of a server of the store in `folder`, whose issuer is [`TOKEN_ISSUER`] and whose
/// configuration ends with `tables`, with its manual clock.
pub(super) fn door_in(
    folder: &Path,
    tables: &str,
) -> (CountedDoor, &'static Shared, Vec<u8>, Arc<ManualClock>) {
    door_on(folder, tables, |opened, _| opened)
}

/// The door of [`door_in`] on the store `faulty` makes of the one in `folder`, with its clock.
pub(super) fn door_on(
    folder: &Path,
    tables: &str,
    faulty: impl FnOnce(ProvedStore, &Arc<ManualClock>) -> ProvedStore,
) -> (CountedDoor, &'static Shared, Vec<u8>, Arc<ManualClock>) {
    door_with(folder, tables, silent(), faulty)
}

/// The door of [`door_on`] with the Accipiter `accipiter`.
pub(super) fn door_with(
    folder: &Path,
    tables: &str,
    accipiter: Arc<dyn Accipiter>,
    faulty: impl FnOnce(ProvedStore, &Arc<ManualClock>) -> ProvedStore,
) -> (CountedDoor, &'static Shared, Vec<u8>, Arc<ManualClock>) {
    let text = configuration_text(folder, free_port()).replace(ISSUER, TOKEN_ISSUER) + tables;
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        NOW_SECONDS * 1_000_000_000,
    )));
    let script = script();
    let randomness: &'static dyn Randomness =
        Box::leak(Box::new(ScriptedRandomness::new(script.clone())));
    let store = faulty(folder_store(folder, &clock), &clock);
    let neighbors = (Arc::new(Provider::new()) as _, accipiter);
    let (shared, configuration) = built_with(store, &text, &clock, randomness, neighbors);
    let door = web_door(shared, &configuration).unwrap();
    (door, shared, script, clock)
}

/// The session cookie the sign-in set: the 32 bytes of the script whose SHA-256 names the one
/// session of the index (STO-2.3), as its cookie writes them.
fn session_cookie(shared: &Shared, script: &[u8]) -> String {
    let sessions = shared.index.of_sid("provider-session-1").unwrap();
    assert_eq!(sessions.len(), 1);
    let name = sessions[0]
        .as_str()
        .trim_start_matches("sessions/")
        .to_owned();
    let identifier = script
        .windows(32)
        .find(|window| {
            let mut digest = String::new();
            for byte in ceyx_crypto::sha256(window) {
                let _ = write!(digest, "{byte:02x}");
            }
            digest == name
        })
        .unwrap();
    let mut cookie = String::from("__Host-Http-ceyx-session=");
    for byte in identifier {
        let _ = write!(cookie, "{byte:02x}");
    }
    cookie
}

/// The answer of `door` to `request`.
pub(super) fn answer(door: &CountedDoor, request: InboundRequest) -> Reply {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(door.handle(request))
}

#[test]
fn adm_8_5_test_case_24_the_cookies_after_a_sign_in_starts_and_after_it_ends() {
    let (door, _, _) = door("door-cookies");
    let started = format!("{:?}", answer(&door, get("/signin", &[])));
    assert!(
        started.contains("cookies: [Set(SignInAttempt, CookieValue(..))],"),
        "{started}"
    );
    let target =
        format!("/signin/return?state={STATE}&code=invented-code&iss=https%3A%2F%2Fid.example.com");
    let attempt = format!("__Host-ceyx-signin={ATTEMPT_COOKIE}");
    let ended = format!("{:?}", answer(&door, get(&target, &[("Cookie", &attempt)])));
    assert!(
        ended.contains("cookies: [Set(Session, CookieValue(..)), Clear(SignInAttempt)],"),
        "{ended}"
    );
}

#[test]
fn adm_8_12_test_case_29_a_json_answer_and_an_event_stream_through_the_door() {
    let (door, shared, script) = door("door-bodies");
    let _ = answer(&door, get("/signin", &[]));
    let target =
        format!("/signin/return?state={STATE}&code=invented-code&iss=https%3A%2F%2Fid.example.com");
    let attempt = format!("__Host-ceyx-signin={ATTEMPT_COOKIE}");
    let _ = answer(&door, get(&target, &[("Cookie", &attempt)]));
    let cookie = session_cookie(shared, &script);
    let headers = [("Cookie", cookie.as_str()), ("Ceyx-Request", "auto")];
    let capabilities = format!("{:?}", answer(&door, get("/api/v1/capabilities", &headers)));
    assert!(capabilities.contains("body: Json("), "{capabilities}");
    let stream = format!("{:?}", answer(&door, get("/api/v1/events", &headers)));
    assert!(stream.contains("body: EventStream("), "{stream}");
}

#[test]
fn con_15_15_rol_7_1_a_person_reads_their_own_sign_in_through_get_activity() {
    let folder = folder("door-activity");
    let text = configuration_text(&folder, free_port()).replace(ISSUER, TOKEN_ISSUER)
        + "\n[roles]\nauthors = [\"bi-authors\"]\n";
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        NOW_SECONDS * 1_000_000_000,
    )));
    let script = script();
    let randomness: &'static dyn Randomness =
        Box::leak(Box::new(ScriptedRandomness::new(script.clone())));
    let (shared, configuration) = built(
        &folder,
        &text,
        &clock,
        randomness,
        Arc::new(Provider::new()),
    );
    let secrets = read_secrets(&configuration, &super::secrets()).unwrap();
    let door = web_door(shared, &configuration)
        .unwrap()
        .with_activity(&secrets)
        .unwrap();
    let _ = answer(&door, get("/signin", &[]));
    let target =
        format!("/signin/return?state={STATE}&code=invented-code&iss=https%3A%2F%2Fid.example.com");
    let attempt = format!("__Host-ceyx-signin={ATTEMPT_COOKIE}");
    let _ = answer(&door, get(&target, &[("Cookie", &attempt)]));
    let cookie = session_cookie(shared, &script);
    let headers = [("Cookie", cookie.as_str()), ("Ceyx-Request", "auto")];
    let page = format!("{:?}", answer(&door, get("/api/v1/activity", &headers)));
    let start = page.find("body: Json([").unwrap() + "body: Json([".len();
    let end = start + page[start..].find("])").unwrap();
    let bytes: Vec<u8> = page[start..end]
        .split(", ")
        .map(|byte| byte.parse().unwrap())
        .collect();
    let body = String::from_utf8(bytes).unwrap();
    assert!(body.contains("\"act\":\"sign_in\""), "{body}");
    assert!(body.contains("person-0001"), "{body}");
    let without = format!(
        "{:?}",
        answer(&door, get("/api/v1/activity", &[("Ceyx-Request", "auto")]))
    );
    assert!(without.contains("CYX_SIGN_REQUIRED"), "{without}");
    ceyx_web_door::sign_out::BackChannelPorts::refused(&crate::server::handlers::ServerPorts(
        shared,
    ));
}

/// Signs in through `door`, whose shared state is `shared` and whose randomness `script`, and
/// gives the headers of a request of the browser with the session cookie.
pub(super) fn signed_in(door: &CountedDoor, shared: &Shared, script: &[u8]) -> String {
    let _ = answer(door, get("/signin", &[]));
    let target =
        format!("/signin/return?state={STATE}&code=invented-code&iss=https%3A%2F%2Fid.example.com");
    let attempt = format!("__Host-ceyx-signin={ATTEMPT_COOKIE}");
    let _ = answer(door, get(&target, &[("Cookie", &attempt)]));
    session_cookie(shared, script)
}

#[test]
fn adm_5_6_a_signed_in_request_to_me_is_counted_and_answered_by_its_route() {
    let (door, shared, script) = door("door-limit-me");
    let cookie = signed_in(&door, shared, &script);
    let headers = [("Cookie", cookie.as_str()), ("Ceyx-Request", "auto")];
    let me = format!("{:?}", answer(&door, get("/api/v1/me", &headers)));
    assert!(me.contains("body: Json("), "{me}");
}

/// Two invented Ed25519 keys of `keys.signing`, as PEM: the old one, then the new one.
const SIGNING_KEYS: [&str; 2] = [
    "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
     -----END PRIVATE KEY-----\n",
    "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEICEiIyQlJicoKSorLC0uLzAxMjM0NTY3ODk6Ozw9Pj9A\n\
     -----END PRIVATE KEY-----\n",
];

/// The door of a configuration of 0.3.0 with `limits.requests_per_minute = 300` and the two
/// keys of [`SIGNING_KEYS`] in `keys.signing`, over the shared state of [`door`].
fn door_of_0_3_0(name: &str) -> (CountedDoor, &'static Shared, Vec<u8>) {
    let (_, shared, script) = door(name);
    let text = configuration_text(&folder(&format!("{name}-0-3-0")), free_port()).replace(
        "signing = [{ env = \"SIGNING_KEY\" }]\n",
        "signing = [{ env = \"SIGNING_KEY_OLD\" }, { env = \"SIGNING_KEY_NEW\" }]\n",
    ) + "\n[limits]\nrequests_per_minute = 300\n";
    let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let mut values = super::secrets().0;
    values.insert("SIGNING_KEY_OLD", SIGNING_KEYS[0]);
    values.insert("SIGNING_KEY_NEW", SIGNING_KEYS[1]);
    let secrets = read_secrets(&configuration, &super::Secrets(values)).unwrap();
    let door = web_door(shared, &configuration)
        .unwrap()
        .with_key_set(&secrets)
        .unwrap();
    (door, shared, script)
}

/// The bytes of the JSON body of the answer `answer`, from its form for debugging.
pub(in crate::server) fn json_body(answer: &str) -> String {
    let start = answer.find("body: Json([").unwrap() + "body: Json([".len();
    let end = start + answer[start..].find("])").unwrap();
    let bytes: Vec<u8> = answer[start..end]
        .split(", ")
        .map(|byte| byte.parse().unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn sgn_11_2_the_door_of_the_server_publishes_both_keys_of_keys_signing_in_their_order() {
    let (both, _, _) = door_of_0_3_0("door-key-set");
    let keys = json_body(&format!(
        "{:?}",
        answer(&both, get("/.well-known/ceyx-keys", &[]))
    ));
    assert_eq!(keys.matches("\"kid\":").count(), 2, "{keys}");
    assert_eq!(keys.matches("\"alg\":\"EdDSA\"").count(), 2, "{keys}");
    assert!(!keys.contains("\"d\":"), "{keys}");
    let (empty, _, _) = door("door-key-set-empty");
    let none = json_body(&format!(
        "{:?}",
        answer(
            &empty
                .with_key_set(&ceyx_configuration::Secrets::default())
                .unwrap(),
            get("/.well-known/ceyx-keys", &[])
        )
    ));
    assert_eq!(none, "{\"keys\":[]}");
}

#[test]
fn adm_5_2_request_301_of_a_person_through_the_door_of_the_server_waits() {
    let (door, shared, script) = door_of_0_3_0("door-limit-301");
    let cookie = signed_in(&door, shared, &script);
    let headers = [("Cookie", cookie.as_str()), ("Ceyx-Request", "auto")];
    for request in 0..300 {
        let reply = format!("{:?}", answer(&door, get("/api/v1/capabilities", &headers)));
        assert!(reply.contains("body: Json("), "{request}: {reply}");
    }
    let refused = format!("{:?}", answer(&door, get("/api/v1/capabilities", &headers)));
    assert!(refused.contains("CYX_ADM_TOO_MANY_REQUESTS"), "{refused}");
    assert!(refused.contains("RetryAfterSeconds(60)"), "{refused}");
}
