//! Several issuers on one server (REL-5.1, REL-5.6 to REL-5.8): one that does not answer makes no
//! request wait, delays no session of another and keeps no server from being ready; a sign-out
//! token of none asks no provider.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, Randomness, WallTime};
use ceyx_configuration::{Registry, read, read_secrets};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    HealthIdentityProviderState, SessionsSessionDevice, SessionsSessionKind,
};
use ceyx_crypto::SystemRandomness;
use ceyx_http_server::RequestHead;
use ceyx_index::session::{SessionEntry, SessionPerson};
use ceyx_roles::{Groups, Role};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::{
    ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest, SecretText,
};
use ceyx_sign_in::session::{SessionRecord, SessionTokens};
use ceyx_storage::session::{SessionIdentifier, TokenGeneration};
use ceyx_web_door::admin::HealthPorts;
use ceyx_web_door::capabilities::RoleOfRequest;
use ceyx_web_door::sign_out::{BackChannelPorts, SignOutPorts};

use super::{ISSUER, built, configuration, folder, free_port, secrets};
use crate::server::handlers::ServerPorts;
use crate::server::issuer::KnownIssuer;
use crate::server::renewing::keep_renewing;
use crate::server::rounds::keep_issuers;
use crate::server::settings::ServerValues;
use crate::server::shared::Shared;

/// The issuer of the second entry.
const PARTNER: &str = "https://partner.example";

/// The instant the manual clock starts at, in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_200_000_000_000;

/// How many times the tests let the server work before they give up.
const MOST_TURNS: usize = 30_000;

/// Both providers: the second answers no refresh at all, and nothing while it is down.
#[derive(Default)]
struct Providers {
    /// The tokens asked of each, by its place.
    asked: [AtomicBool; 2],
    /// Whether the second is down.
    partner_is_down: AtomicBool,
}

impl ProviderCalls for Providers {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let is_partner = request.address.starts_with(PARTNER);
        let issuer = if is_partner { PARTNER } else { ISSUER };
        if is_partner && self.partner_is_down.load(Ordering::SeqCst) {
            return Box::pin(async {
                Ok(Ok(ProviderReply {
                    status: 503,
                    body: Vec::new(),
                }))
            });
        }
        let (status, body) = if request.address.ends_with("/token") {
            self.asked[usize::from(is_partner)].store(true, Ordering::SeqCst);
            if is_partner {
                return Box::pin(std::future::pending());
            }
            (400, "{\"error\":\"invalid_grant\"}".to_owned())
        } else if request.address.ends_with("/keys") {
            (200, "{\"keys\":[]}".to_owned())
        } else {
            let document = format!(
                "{{\"issuer\":\"{issuer}\",\"authorization_endpoint\":\"{issuer}/authorize\",\
                 \"token_endpoint\":\"{issuer}/token\",\"jwks_uri\":\"{issuer}/keys\"}}"
            );
            (200, document)
        };
        Box::pin(async move {
            Ok(Ok(ProviderReply {
                status,
                body: body.into_bytes(),
            }))
        })
    }
}

/// A server of the store folder `name` with both entries, its providers and its clock.
fn state(name: &str) -> (&'static Shared, Arc<Providers>, Arc<ManualClock>) {
    let folder = folder(name);
    let partner = format!(
        "\n[[identity.issuers]]\nid = \"partner\"\nname = \"Invented Partner\"\n\
         issuer = \"{PARTNER}\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CLIENT_SECRET\" }}\n"
    );
    let text = std::fs::read_to_string(configuration(&folder, free_port())).unwrap() + &partner;
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        START_NANOSECONDS,
    )));
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let providers = Arc::new(Providers::default());
    let calls: Arc<dyn ProviderCalls> = Arc::clone(&providers) as _;
    (
        built(&folder, &text, &clock, randomness, calls).0,
        providers,
        clock,
    )
}

/// Opens the session of the bytes `byte`, of a person of `issuer`, its access token due for
/// renewal (SGN-5.3), and gives a request on it.
async fn open_session(shared: &Shared, byte: u8, issuer: &str) -> RequestHead {
    let now = shared.clock.wall_time();
    let groups = Node::List(vec![Node::Text("invented-readers".to_owned())]);
    let record = SessionRecord {
        entry: SessionEntry {
            person: SessionPerson::new(issuer.to_owned(), "invented-person-0001".to_owned()),
            sid: None,
            kind: SessionsSessionKind::Person,
            started: now,
        },
        role: Role::Reader,
        groups: Groups::from_claim(Some(&groups)),
        device: SessionsSessionDevice::Computer,
        last_used: now,
        tokens: SessionTokens {
            access_token: SecretText::new("invented-access-token-0001".to_owned()),
            refresh_token: Some(SecretText::new("invented-refresh-token-0001".to_owned())),
            access_expires: now + Duration::from_secs(30),
            generation: TokenGeneration::FIRST,
            acceptance: TokenAcceptance::Accepted,
        },
        openings: Vec::new(),
    };
    let sequence = SessionIdentifier::from_bytes([byte; 32])
        .sequence()
        .unwrap();
    let step = record.step().unwrap();
    let steps = shared.sealed_steps();
    steps.write(&sequence, None, step).await.unwrap().unwrap();
    shared.index.created(sequence, record.entry).unwrap();
    let cookie = format!(
        "__Host-Http-ceyx-session={}",
        format!("{byte:02x}").repeat(32)
    );
    RequestHead {
        method: "GET".to_owned(),
        target: "/api/v1/capabilities".to_owned(),
        headers: vec![("cookie".to_owned(), cookie.into_bytes())],
    }
}

/// Lets the server work until `done` holds, `clock` moving 10 milliseconds at each turn.
async fn until(clock: &ManualClock, what: &str, done: impl Fn() -> bool) {
    for _ in 0..MOST_TURNS {
        if done() {
            return;
        }
        tokio::task::yield_now().await;
        std::thread::sleep(Duration::from_millis(1));
        clock.advance(Duration::from_millis(10));
    }
    panic!("the server did not get to {what}");
}

/// Runs `work` to its end on a runtime of its own.
fn block_on<F: Future>(work: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(work)
}

#[test]
fn rel_5_1_a_provider_that_does_not_answer_a_renewal_holds_no_request_and_no_session_of_another() {
    let (shared, providers, clock) = state("issuers-renewal");
    let ports = ServerPorts(shared);
    block_on(async {
        for index in 0..2 {
            shared.refresh_issuer(index).await.unwrap();
        }
        let partner = open_session(shared, 0x07, PARTNER).await;
        assert_eq!(ports.role_of(&partner).await, Ok(Role::Reader));
        let renewing = tokio::spawn(keep_renewing(shared));
        let asked = |place: usize| providers.asked[place].load(Ordering::SeqCst);
        until(&clock, "the refresh of the partner", || asked(1)).await;
        let first = open_session(shared, 0x08, ISSUER).await;
        assert_eq!(ports.role_of(&partner).await, Ok(Role::Reader));
        assert_eq!(ports.role_of(&first).await, Ok(Role::Reader));
        until(&clock, "the refresh of the first", || asked(0)).await;
        until(&clock, "its end", || shared.renewing.count() == 1).await;
        let ended = Err(Failure::new(ErrorCode::SIGN_SESSION_ENDED));
        assert_eq!(ports.role_of(&first).await, ended);
        assert_eq!(ports.role_of(&partner).await, Ok(Role::Reader));
        renewing.abort();
    });
}

/// What Health observes of each identity provider: its `id`, its name and whether it was reached.
async fn observed(ports: &ServerPorts) -> Vec<(String, String, bool)> {
    let observed = ports.observed().await.unwrap();
    observed
        .identity_providers
        .into_iter()
        .map(|provider| {
            let reached = provider.state == HealthIdentityProviderState::Reachable;
            (provider.id.as_str().to_owned(), provider.name, reached)
        })
        .collect()
}

/// Both providers as Health observes them, each `reached` or not.
fn both(reached: [bool; 2]) -> Vec<(String, String, bool)> {
    let provider = |id: &str, name: &str, reached| (id.to_owned(), name.to_owned(), reached);
    vec![
        provider("people", "issuer.example", reached[0]),
        provider("partner", "Invented Partner", reached[1]),
    ]
}

#[test]
fn rel_5_7_rel_5_8_a_server_is_ready_with_one_issuer_and_reads_the_other_once_it_answers() {
    let (shared, providers, clock) = state("issuers-one-down");
    providers.partner_is_down.store(true, Ordering::SeqCst);
    let ports = ServerPorts(shared);
    block_on(async {
        assert!(!shared.issuers.is_loaded());
        assert_eq!(observed(&ports).await, both([false, false]));
        let keeping = tokio::spawn(keep_issuers(shared));
        let all_read = || shared.issuers.iter().all(|one| one.last_read().is_some());
        until(&clock, "both reads", all_read).await;
        assert!(shared.issuers.is_loaded(), "one is enough");
        assert_eq!(observed(&ports).await, both([true, false]));
        assert!(ports.provider(ISSUER).await.is_some());
        assert!(ports.provider(PARTNER).await.is_none());
        providers.partner_is_down.store(false, Ordering::SeqCst);
        let partner_loaded = || shared.issuers.of(1).is_some_and(KnownIssuer::is_loaded);
        until(&clock, "the read of the partner", partner_loaded).await;
        assert_eq!(observed(&ports).await, both([true, true]));
        assert!(ports.provider("https://nobody.example").await.is_none());
        shared.begin_stopping();
        until(&clock, "the stop", || keeping.is_finished()).await;
        keeping.await.unwrap();
    });
}

#[test]
fn rel_5_6_a_sign_out_token_of_no_configured_issuer_is_refused_and_asks_no_provider() {
    let (shared, _, _) = state("issuers-no-issuer");
    let ports = ServerPorts(shared);
    // {"iss":"https://nobody.example"} and a token of no issuer.
    for token in [
        "e30.eyJpc3MiOiJodHRwczovL25vYm9keS5leGFtcGxlIn0.AA",
        "e30.e30.AA",
        "not-a-token",
    ] {
        let outcome = block_on(ports.sign_out(SecretText::new(token.to_owned())));
        assert_eq!(outcome, Err(Failure::new(ErrorCode::SIGN_TOKEN_INVALID)));
    }
    assert!(
        shared
            .issuers
            .iter()
            .all(|known| known.last_read().is_none())
    );
}

/// The resource the sign-ins at each of two entries send, the table `accipiter` being `accipiter`.
fn resources_with(accipiter: &str) -> Vec<Option<String>> {
    let folder = folder("issuers-resource");
    let text = std::fs::read_to_string(configuration(&folder, free_port())).unwrap();
    let (before, _) = text.split_once("[accipiter]").unwrap();
    let partner = format!(
        "[[identity.issuers]]\nid = \"partner\"\nissuer = \"{PARTNER}\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CLIENT_SECRET\" }}\n"
    );
    let text = format!("{before}{accipiter}\n{partner}");
    let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let secrets = read_secrets(&configuration, &secrets()).unwrap();
    let values = ServerValues::read(&configuration, &secrets).unwrap();
    let resources = values.entries.iter().map(|entry| {
        let resource = entry.attempts.resource.as_ref();
        resource.map(|resource| resource.as_str().to_owned())
    });
    resources.collect()
}

#[test]
fn sgn_5_1_test_case_56_every_entry_names_accipiter_only_when_its_resource_is_an_address() {
    let sent = |text: &str| vec![Some(text.to_owned()); 2];
    let address = "[accipiter]\naddress = \"https://accipiter.example\"\n";
    let of = |resource: &str| resources_with(&format!("{address}resource = \"{resource}\"\n"));
    assert_eq!(resources_with(address), sent("https://accipiter.example"));
    assert_eq!(of("https://api.example/v1"), sent("https://api.example/v1"));
    assert_eq!(of("accipiter"), [None, None]);
    assert_eq!(of("https://api.example/#part"), [None, None]);
    assert_eq!(resources_with(""), [None, None]);
}
