//! The parts of the real installation that need no server: the provider, the moved clock, the
//! configuration and the JSON.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_configuration::{Registry, SecretSource, read as read_configuration, read_secrets};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm, verify_compact_jws};
use ceyx_http_client::Method;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderRequest};

use crate::installation::json::{list, member, read, text, texts};
use crate::installation::provider::{InventedProvider, code_of};
use crate::installation::role::ceyx_of;
use crate::installation::shifted_clock::{Shift, ShiftedClock};
use crate::installation::{ISSUER, configuration};

/// The secrets of the installation, in variables.
struct Secrets;

impl SecretSource for Secrets {
    fn read_file(&self, _: &std::path::Path) -> Option<Vec<u8>> {
        None
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        configuration::SECRETS
            .iter()
            .find_map(|(held, value)| (*held == name).then(|| (*value).to_owned()))
    }
}

/// A manual clock at 2026-12-23T03:00:00Z.
fn clock() -> ManualClock {
    ManualClock::new(WallTime::from_unix_nanoseconds(1_797_994_800_000_000_000))
}

/// The status and the body the provider answers to `path` with the form `body`.
async fn answer(path: &str, body: String) -> (u16, Vec<u8>) {
    let provider = InventedProvider::new(Arc::new(clock())).unwrap();
    let request = ProviderRequest {
        method: Method::Post,
        address: format!("{ISSUER}{path}"),
        headers: Vec::new(),
        body: body.into_bytes(),
    };
    let reply = provider.call(request).await.unwrap().unwrap();
    (reply.status, reply.body)
}

#[tokio::test]
async fn prf_9_1_any_server_renews_a_session_another_signed_in() {
    let (_, keys) = answer("/keys", String::new()).await;
    let keys = JsonWebKeySet::read(&keys).unwrap();
    let code = code_of("ada", &["authors", "team-0"], "a-nonce_1");
    let form = format!("grant_type=authorization_code&code={code}&code_verifier=x");
    let mut nonce = Some("a-nonce_1");
    let mut form = form;
    for _ in 0..2 {
        let (status, tokens) = answer("/token", form).await;
        let tokens = read(&tokens).unwrap();
        assert_eq!(status, 200);
        let token = text(&tokens, "id_token").unwrap();
        let signed = verify_compact_jws(token, &[SignatureAlgorithm::EdDsa], &keys).unwrap();
        let claims = read(signed.payload()).unwrap();
        assert_eq!(text(&claims, "iss"), Some(ISSUER));
        assert_eq!(text(&claims, "sub"), Some("ada"));
        assert_eq!(texts(&claims, "groups"), ["authors", "team-0"]);
        assert_eq!(text(&claims, "nonce"), nonce.take());
        let refresh = text(&tokens, "refresh_token").unwrap();
        form = format!("grant_type=refresh_token&refresh_token={refresh}");
    }
}

#[tokio::test]
async fn prf_9_1_the_provider_is_discovered_and_refuses_what_it_does_not_serve() {
    let (status, found) = answer("/.well-known/openid-configuration", String::new()).await;
    assert_eq!(status, 200);
    assert_eq!(text(&read(&found).unwrap(), "issuer"), Some(ISSUER));
    assert_eq!(answer("/elsewhere", String::new()).await.0, 400);
    assert_eq!(
        answer("/token", "grant_type=password".to_owned()).await.0,
        400
    );
}

#[test]
fn prf_9_1_a_moved_clock_changes_the_wall_time_alone() {
    let (inner, shift) = (clock(), Shift::default());
    let moved = ShiftedClock::new(inner.clone(), shift.clone());
    shift.follow(&Shift::line(-2_500));
    shift.follow("clock soon\n");
    let behind = inner.wall_time().unix_nanoseconds() - moved.wall_time().unix_nanoseconds();
    assert_eq!(behind, 2_500_000_000);
    assert_eq!(moved.monotonic(), inner.monotonic());
    let mut wait = Box::pin(moved.sleep(Duration::from_secs(1)));
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    assert!(wait.as_mut().poll(&mut context).is_pending());
    inner.advance(Duration::from_secs(1));
    assert!(wait.as_mut().poll(&mut context).is_ready());
}

#[test]
fn prf_9_1_the_configuration_of_a_server_is_one_of_an_installation() {
    let storage = "[storage]\nendpoint = 'http://127.0.0.1:1'\nbucket = 'invented'\n\
                   addressing = \"path\"\n";
    let teams = ["team-0".to_owned(), "team-1".to_owned()];
    let text = configuration::text(storage, 8_443, &teams);
    let read = read_configuration(&text, &Registry::installation_0_4_0()).unwrap();
    assert!(read_secrets(&read, &Secrets).is_ok(), "{text}");
}

#[test]
fn prf_9_3_a_document_that_is_no_object_holds_nothing() {
    assert!(read(b"[1]").is_none());
    let object = read(b"{\"a\":\"b\",\"c\":[1,\"d\"],\"e\":1}").unwrap();
    assert_eq!(texts(&object, "c"), ["d"]);
    assert_eq!((list(&object, "a").len(), text(&object, "e")), (0, None));
    let inner = member(&object, "a").unwrap();
    assert!(member(inner, "a").is_none(), "a text has no member");
}

#[test]
fn prf_8_3_a_server_is_started_from_the_path_of_another_executable() {
    let command = ceyx_of(std::path::Path::new("/invented/reference"));
    assert_eq!(command.get_program(), "/invented/reference");
    let given = |name: &str| command.get_envs().find(|(held, _)| *held == name);
    let role = given("CEYX_MEASURED_ROLE").unwrap().1;
    assert_eq!(role, Some(std::ffi::OsStr::new("ceyx")));
    for (name, value) in configuration::SECRETS {
        assert_eq!(given(name).unwrap().1, Some(std::ffi::OsStr::new(value)));
    }
    assert_eq!(given("CEYX_CONFIG").unwrap().1, None, "it is removed");
}
