//! The renewal of the sessions' tokens on a server state built as `ceyx serve` builds it, with
//! a manual clock (SGN-5.3, SGN-5.5): a session met on a request is renewed when due, tried
//! again after its pause while the provider cannot be reached, and ended when it refuses.

use std::sync::Arc;
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, Randomness, WallTime};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind};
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
use ceyx_web_door::capabilities::RoleOfRequest;

use super::{ISSUER, built, configuration, folder, free_port};
use crate::server::handlers::ServerPorts;
use crate::server::renewing::keep_renewing;
use crate::server::shared::Shared;

/// The instant the manual clock starts at, in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_200_000_000_000;

/// The bytes of the session identifier of the tests.
const SESSION_BYTE: u8 = 0x07;

/// How many times the tests let the server work before they give up.
const MOST_TURNS: usize = 30_000;

/// The real pause of each turn, for the reads and writes of the store folder: at most 30
/// seconds in all.
const TURN_PAUSE: Duration = Duration::from_millis(1);

/// How far the manual clock moves at each turn.
const TURN_STEP: Duration = Duration::from_millis(10);

/// A provider whose discovery document passes SGN-2.2, whose key set is empty, and whose token
/// endpoint answers `token_status`, counting its calls.
struct TokenProvider {
    /// The status of the token endpoint.
    token_status: AtomicU16,
    /// The calls to the token endpoint.
    token_calls: AtomicUsize,
}

impl TokenProvider {
    /// A provider whose token endpoint cannot be reached: it answers 503.
    fn unreachable() -> Arc<Self> {
        Arc::new(Self {
            token_status: AtomicU16::new(503),
            token_calls: AtomicUsize::new(0),
        })
    }

    /// The calls to the token endpoint so far.
    fn calls(&self) -> usize {
        self.token_calls.load(Ordering::SeqCst)
    }
}

impl ProviderCalls for TokenProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let (status, body) = if request.address.ends_with("/keys") {
            (200, "{\"keys\":[]}".to_owned())
        } else if request.address.ends_with("/token") {
            self.token_calls.fetch_add(1, Ordering::SeqCst);
            (
                self.token_status.load(Ordering::SeqCst),
                "{\"error\":\"invalid_grant\"}".to_owned(),
            )
        } else {
            (
                200,
                format!(
                    "{{\"issuer\":\"{ISSUER}\",\"authorization_endpoint\":\"{ISSUER}/authorize\",\
                     \"token_endpoint\":\"{ISSUER}/token\",\"jwks_uri\":\"{ISSUER}/keys\"}}"
                ),
            )
        };
        Box::pin(async move {
            Ok(Ok(ProviderReply {
                status,
                body: body.into_bytes(),
            }))
        })
    }
}

/// The record of a live session whose access token expires 30 seconds after `now`: due for
/// renewal (SGN-5.3).
fn due_record(now: WallTime) -> SessionRecord {
    SessionRecord {
        entry: SessionEntry {
            person: SessionPerson::new(ISSUER.to_owned(), "invented-person-0001".to_owned()),
            sid: None,
            kind: SessionsSessionKind::Person,
            started: now,
        },
        role: Role::Reader,
        groups: Groups::from_claim(Some(&Node::List(vec![Node::Text(
            "invented-readers".to_owned(),
        )]))),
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
    }
}

/// A request with the cookie of the session of the tests.
fn session_request() -> RequestHead {
    let cookie = format!("{SESSION_BYTE:02x}").repeat(32);
    RequestHead {
        method: "GET".to_owned(),
        target: "/api/v1/capabilities".to_owned(),
        headers: vec![(
            "cookie".to_owned(),
            format!("__Host-Http-ceyx-session={cookie}").into_bytes(),
        )],
    }
}

/// Writes the session of the tests, due for renewal, and holds it in the index, as sign-in does.
async fn open_session(shared: &Shared) {
    let identifier = SessionIdentifier::from_bytes([SESSION_BYTE; 32]);
    let sequence = identifier.sequence().unwrap();
    let record = due_record(shared.clock.wall_time());
    shared
        .sealed_steps()
        .write(&sequence, None, record.step().unwrap())
        .await
        .unwrap()
        .unwrap();
    shared.index.created(sequence, record.entry).unwrap();
}

/// Lets the server work until `done` holds, `clock` moving 10 milliseconds at each turn.
async fn until(clock: &ManualClock, done: impl Fn() -> bool) {
    for _ in 0..MOST_TURNS {
        if done() {
            return;
        }
        tokio::task::yield_now().await;
        std::thread::sleep(TURN_PAUSE);
        clock.advance(TURN_STEP);
    }
    panic!("the server did not get there");
}

/// A server state of the store folder `name`, its clock the manual `clock` and its provider
/// `provider`.
fn renewal_state(
    name: &str,
    clock: &Arc<ManualClock>,
    provider: &Arc<TokenProvider>,
) -> &'static Shared {
    let folder = folder(name);
    let text = std::fs::read_to_string(configuration(&folder, free_port())).unwrap();
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let calls: Arc<dyn ProviderCalls> = Arc::clone(provider) as _;
    built(&folder, &text, clock, randomness, calls).0
}

#[test]
fn sgn_5_3_sgn_5_5_a_session_met_is_renewed_tried_again_and_ended_when_refused() {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        START_NANOSECONDS,
    )));
    let provider = TokenProvider::unreachable();
    let shared = renewal_state("renewal", &clock, &provider);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let head = session_request();
    let ports = ServerPorts(shared);
    runtime.block_on(async {
        open_session(shared).await;
        assert_eq!(ports.role_of(&head).await.unwrap(), Role::Reader);
        let renewing = tokio::spawn(keep_renewing(shared));
        for _ in 0..MOST_TURNS / 100 {
            tokio::task::yield_now().await;
            std::thread::sleep(TURN_PAUSE);
        }
        assert_eq!(provider.calls(), 0, "no issuer yet");
        shared.refresh_issuer(0).await.unwrap();
        until(&clock, || provider.calls() == 1).await;
        assert_eq!(
            shared.renewing.count(),
            1,
            "unreachable: the session goes on"
        );
        assert_eq!(ports.role_of(&head).await.unwrap(), Role::Reader);
        provider.token_status.store(400, Ordering::SeqCst);
        until(&clock, || provider.calls() == 2).await;
        until(&clock, || shared.renewing.count() == 0).await;
        assert_eq!(
            ports.role_of(&head).await,
            Err(Failure::new(ErrorCode::SIGN_SESSION_ENDED))
        );
        shared.begin_stopping();
        until(&clock, || renewing.is_finished()).await;
        renewing.await.unwrap();
    });
}
