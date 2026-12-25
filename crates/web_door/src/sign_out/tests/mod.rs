//! The tests of the handlers of `POST /signout` and `POST /backchannel-logout` (SGN-7.1,
//! SGN-7.2, CON-45.6, CON-45.7), over ports in memory.

mod records;
mod refusals;

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use ceyx_activity_log::record::Act;
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::ActivityRecordAct;
use ceyx_http_server::{
    CookieName, FoundRoute, Handler, InboundRequest, Reply, ReplyBody, RequestBody, RequestHead,
    RouteFound, SetCookie, Status,
};
use ceyx_index::session::SessionPerson;
use ceyx_sign_in::attempt::{GroupsSource, ProviderMetadata, SecretText};
use ceyx_sign_in::id_token::MOST_TOKEN_BYTES;
use ceyx_sign_in::sign_out::{BackChannelOutcome, SignOutSettings, SignedOut};
use uuid::Uuid;

use super::{BackChannelHandler, BackChannelPorts, SignOutFuture, SignOutHandler, SignOutPorts};
use crate::route_table;

/// The issuer of the provider.
const ISSUER: &str = "https://id.example.test/realms/ceyx";

/// The media type of a form.
const FORM: &str = "application/x-www-form-urlencoded";

/// The ports of `POST /signout`: what ending the session gives, and the provider.
struct SignOutFakes {
    /// What ending the session gives.
    signed_out: Result<SignedOut, Failure>,
    /// The provider, or `None` when discovery fails.
    provider: Option<ProviderMetadata>,
    /// The acts recorded.
    recorded: Mutex<Vec<Act>>,
    /// The issuers whose provider was asked for.
    asked: Mutex<Vec<String>>,
    /// Whether recording fails.
    failing: bool,
}

impl SignOutPorts for SignOutFakes {
    fn end_session<'port>(
        &'port self,
        _: &'port RequestHead,
    ) -> SignOutFuture<'port, Result<SignedOut, Failure>> {
        Box::pin(std::future::ready(self.signed_out.clone()))
    }

    fn provider<'port>(
        &'port self,
        issuer: &'port str,
    ) -> SignOutFuture<'port, Option<ProviderMetadata>> {
        self.asked.lock().unwrap().push(issuer.to_owned());
        Box::pin(std::future::ready(self.provider.clone()))
    }

    fn record<'port>(&'port self, act: &'port Act) -> SignOutFuture<'port, Result<(), Failure>> {
        self.recorded.lock().unwrap().push(act.clone());
        Box::pin(std::future::ready(recorded(self.failing)))
    }
}

/// The port of `POST /backchannel-logout`: what it answers, and the tokens it received.
struct BackChannelFakes {
    /// What it answers.
    answer: Result<BackChannelOutcome, Failure>,
    /// The tokens it received.
    received: Mutex<Vec<String>>,
    /// The acts recorded.
    recorded: Mutex<Vec<Act>>,
    /// Whether recording fails.
    failing: bool,
    /// The refusals counted without a session (CON-15.9).
    refusals: AtomicUsize,
}

impl BackChannelPorts for BackChannelFakes {
    fn sign_out(
        &self,
        token: SecretText,
    ) -> SignOutFuture<'_, Result<BackChannelOutcome, Failure>> {
        self.received
            .lock()
            .unwrap()
            .push(token.expose().to_owned());
        Box::pin(std::future::ready(self.answer.clone()))
    }

    fn record<'port>(&'port self, act: &'port Act) -> SignOutFuture<'port, Result<(), Failure>> {
        self.recorded.lock().unwrap().push(act.clone());
        Box::pin(std::future::ready(recorded(self.failing)))
    }

    fn refused(&self) {
        self.refusals.fetch_add(1, Ordering::SeqCst);
    }
}

/// What recording answers: `CYX_ACT_UNAVAILABLE` when `failing` (CON-15.4).
fn recorded(failing: bool) -> Result<(), Failure> {
    if failing {
        let wait = RetryAfterSeconds::new(5).unwrap();
        return Err(Failure::retry_after(
            RetryAfterErrorCode::ACT_UNAVAILABLE,
            wait,
        ));
    }
    Ok(())
}

/// The person of the tests.
fn person() -> SessionPerson {
    SessionPerson::new(ISSUER.to_owned(), "person-1".to_owned())
}

/// A request to `POST pattern` with `headers` and `body`.
fn request(pattern: &str, headers: &[(&str, &str)], body: Vec<u8>) -> InboundRequest {
    let table = route_table().unwrap();
    let route = match table.find("POST", pattern) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        _ => panic!("no route {pattern}"),
    };
    InboundRequest {
        request_id: Uuid::from_u128(0x0193_a1b2_7c3d_7e4f_8a5b_6c7d_8e9f_0a21),
        head: RequestHead {
            method: "POST".to_owned(),
            target: pattern.to_owned(),
            headers: headers
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
                .collect(),
        },
        route,
        contract_major: None,
        client_address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        body: RequestBody::from_bytes(body),
    }
}

/// The reply of `handler` to `request`, which never waits.
fn reply_of(handler: &dyn Handler, request: InboundRequest) -> Reply {
    let mut future = handler.handle(request);
    match Pin::new(&mut future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(reply) => reply,
        Poll::Pending => panic!("the handler waits"),
    }
}

/// The provider, with its sign-out endpoint when `end_session` is true.
fn provider(end_session: bool) -> ProviderMetadata {
    let extra = if end_session {
        format!(",\"end_session_endpoint\":\"{ISSUER}/logout\"")
    } else {
        String::new()
    };
    let document = format!(
        "{{\"issuer\":\"{ISSUER}\",\"authorization_endpoint\":\"{ISSUER}/auth\",\
         \"token_endpoint\":\"{ISSUER}/token\",\"jwks_uri\":\"{ISSUER}/certs\"{extra}}}"
    );
    ProviderMetadata::read(document.as_bytes(), ISSUER, GroupsSource::IdToken).unwrap()
}

/// The reply of `POST /signout` when ending the session gives `signed_out` with `provider`.
fn signed_out_reply(
    signed_out: Result<SignedOut, Failure>,
    provider: Option<ProviderMetadata>,
) -> Reply {
    let settings = SignOutSettings {
        issuer: ISSUER.to_owned(),
        client_id: "ceyx-web".to_owned(),
        public_address: "https://ceyx.example.com".to_owned(),
        accepts_logout_hint: true,
    };
    let handler = SignOutHandler::new(
        Arc::new(SignOutFakes {
            signed_out,
            provider,
            recorded: Mutex::new(Vec::new()),
            asked: Mutex::new(Vec::new()),
            failing: false,
        }),
        vec![settings],
    );
    reply_of(&handler, request("/signout", &[], Vec::new()))
}

/// The answer 200 with `ceyx.sign_out` in version `1.0.0`, its `address` when given, that
/// clears the session cookie.
fn answered(address: Option<&str>) -> Reply {
    let address = address.map_or_else(String::new, |address| format!("\"address\":\"{address}\","));
    let document =
        format!("{{{address}\"contract\":\"ceyx.sign_out\",\"contract_version\":\"1.0.0\"}}");
    Reply::new(Status::Ok, ReplyBody::Json(document.into_bytes()))
        .with_cookie(SetCookie::Clear(CookieName::Session))
}

#[test]
fn con_45_6_con_45_9_post_signout_answers_200_with_the_address_with_or_without_logout_hint_or_none()
{
    let valid = Ok(SignedOut::Ended {
        sid: Some("provider-session-1".to_owned()),
        person: person(),
    });
    let return_address =
        "client_id=ceyx-web&post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F";
    assert_eq!(
        signed_out_reply(valid.clone(), Some(provider(true))),
        answered(Some(&format!(
            "{ISSUER}/logout?{return_address}&logout_hint=provider-session-1"
        )))
    );
    assert_eq!(
        signed_out_reply(Ok(SignedOut::NoSession), Some(provider(true))),
        answered(Some(&format!("{ISSUER}/logout?{return_address}")))
    );
    assert_eq!(
        signed_out_reply(valid.clone(), Some(provider(false))),
        answered(None)
    );
    assert_eq!(signed_out_reply(valid, None), answered(None));
}

#[test]
fn rel_5_6_a_sign_out_goes_to_the_entry_of_the_session_and_to_none_of_several_without_one() {
    let entry = |issuer: &str, client: &str| SignOutSettings {
        issuer: issuer.to_owned(),
        client_id: client.to_owned(),
        public_address: "https://ceyx.example.com".to_owned(),
        accepts_logout_hint: false,
    };
    let person_of = |issuer: &str| SessionPerson::new(issuer.to_owned(), "person-1".to_owned());
    let ended = |issuer: &str| SignedOut::Ended {
        sid: None,
        person: person_of(issuer),
    };
    let other = "https://partner.example.test";
    for (signed_out, asked, client) in [
        (ended(ISSUER), Some(ISSUER), Some("ceyx-second")),
        (ended(other), Some(other), Some("ceyx-first")),
        (ended("https://left.example.test"), None, None),
        (SignedOut::NoSession, None, None),
    ] {
        let fakes = Arc::new(SignOutFakes {
            signed_out: Ok(signed_out),
            provider: Some(provider(true)),
            recorded: Mutex::new(Vec::new()),
            asked: Mutex::new(Vec::new()),
            failing: false,
        });
        let entries = vec![entry(other, "ceyx-first"), entry(ISSUER, "ceyx-second")];
        let handler = SignOutHandler::new(Arc::clone(&fakes) as _, entries);
        let reply = reply_of(&handler, request("/signout", &[], Vec::new()));
        let address = client.map(|client| {
            format!(
                "{ISSUER}/logout?client_id={client}&post_logout_redirect_uri=\
                 https%3A%2F%2Fceyx.example.com%2F"
            )
        });
        assert_eq!(reply, answered(address.as_deref()));
        let asked: Vec<String> = asked.into_iter().map(str::to_owned).collect();
        assert_eq!(*fakes.asked.lock().unwrap(), asked);
    }
}

/// The back-channel handler whose port answers `answer`, and the port.
fn back_channel(
    answer: Result<BackChannelOutcome, Failure>,
) -> (BackChannelHandler, Arc<BackChannelFakes>) {
    let fakes = Arc::new(BackChannelFakes {
        answer,
        received: Mutex::new(Vec::new()),
        recorded: Mutex::new(Vec::new()),
        failing: false,
        refusals: AtomicUsize::new(0),
    });
    (BackChannelHandler::new(fakes.clone()), fakes)
}

/// The reply of `handler` to a `POST /backchannel-logout` with `headers` and `body`.
fn posted(handler: &BackChannelHandler, headers: &[(&str, &str)], body: &[u8]) -> Reply {
    reply_of(
        handler,
        request("/backchannel-logout", headers, body.to_vec()),
    )
}

/// The answer of a refused token or body.
fn token_invalid() -> Reply {
    Reply::back_channel_failure(Failure::new(ErrorCode::SIGN_TOKEN_INVALID))
}

#[test]
fn con_45_7_sgn_7_2_post_backchannel_logout_answers_200_for_an_accepted_or_replayed_token() {
    for outcome in [
        BackChannelOutcome::Ended {
            sessions: 1,
            person: Some(person()),
        },
        BackChannelOutcome::AlreadySeen,
        BackChannelOutcome::Ended {
            sessions: 0,
            person: None,
        },
    ] {
        let (handler, fakes) = back_channel(Ok(outcome));
        let reply = posted(
            &handler,
            &[("Content-Type", FORM)],
            b"logout_token=eyJh.eyJp.c2ln&other=1",
        );
        assert_eq!(reply, Reply::new(Status::Ok, ReplyBody::Empty));
        assert_eq!(*fakes.received.lock().unwrap(), ["eyJh.eyJp.c2ln"]);
    }
}

#[test]
fn con_45_7_a_refused_token_answers_400_with_token_invalid() {
    let (handler, _) = back_channel(Err(Failure::new(ErrorCode::SIGN_TOKEN_INVALID)));
    let reply = posted(&handler, &[("Content-Type", FORM)], b"logout_token=a.b.c");
    assert_eq!(reply, token_invalid());
    assert_ne!(
        reply,
        Reply::failure(Failure::new(ErrorCode::SIGN_TOKEN_INVALID))
    );
}

#[test]
fn con_45_7_a_body_without_one_logout_token_answers_400_and_reads_no_token() {
    let mut over = b"logout_token=".to_vec();
    over.resize(MOST_TOKEN_BYTES + over.len() + 1, b'a');
    for (name, headers, body) in [
        (
            "no logout_token",
            vec![("Content-Type", FORM)],
            b"other=a.b.c".to_vec(),
        ),
        ("empty", vec![("Content-Type", FORM)], Vec::new()),
        (
            "twice",
            vec![("Content-Type", FORM)],
            b"logout_token=a.b.c&logout_token=a.b.c".to_vec(),
        ),
        (
            "JSON",
            vec![("Content-Type", "application/json")],
            b"logout_token=a.b.c".to_vec(),
        ),
        ("no media type", vec![], b"logout_token=a.b.c".to_vec()),
        (
            "bad escape",
            vec![("Content-Type", FORM)],
            b"logout_token=a%2".to_vec(),
        ),
        (
            "not UTF-8",
            vec![("Content-Type", FORM)],
            b"logout_token=%FF".to_vec(),
        ),
        (
            "over 16 KiB with its name",
            vec![("Content-Type", FORM)],
            over,
        ),
    ] {
        let (handler, fakes) = back_channel(Ok(BackChannelOutcome::Ended {
            sessions: 1,
            person: Some(person()),
        }));
        assert_eq!(posted(&handler, &headers, &body), token_invalid(), "{name}");
        assert!(fakes.received.lock().unwrap().is_empty(), "{name}");
    }
}

#[test]
fn con_45_7_the_form_is_decoded_and_may_reach_16_kib_with_its_name() {
    let (handler, fakes) = back_channel(Ok(BackChannelOutcome::Ended {
        sessions: 1,
        person: Some(person()),
    }));
    let media_type = "Application/X-WWW-Form-URLEncoded; charset=UTF-8";
    let reply = posted(
        &handler,
        &[("Content-Type", media_type)],
        b"logout_token=a%2Eb+c",
    );
    assert_eq!(reply, Reply::new(Status::Ok, ReplyBody::Empty));
    let mut largest = b"logout_token=".to_vec();
    largest.resize(MOST_TOKEN_BYTES + largest.len(), b'a');
    let reply = posted(&handler, &[("Content-Type", FORM)], &largest);
    assert_eq!(reply, Reply::new(Status::Ok, ReplyBody::Empty));
    let received = fakes.received.lock().unwrap();
    assert_eq!(received[0], "a.b c");
    assert_eq!(received[1].len(), MOST_TOKEN_BYTES);
}

#[test]
fn rol_7_1_con_15_4_a_back_channel_sign_out_that_ended_a_session_is_recorded_through_the_server() {
    for (outcome, recorded) in [
        (
            BackChannelOutcome::Ended {
                sessions: 2,
                person: Some(person()),
            },
            1,
        ),
        (
            BackChannelOutcome::Ended {
                sessions: 0,
                person: None,
            },
            0,
        ),
        (BackChannelOutcome::AlreadySeen, 0),
    ] {
        let (handler, fakes) = back_channel(Ok(outcome));
        let reply = posted(&handler, &[("Content-Type", FORM)], b"logout_token=a.b.c");
        assert_eq!(reply, Reply::new(Status::Ok, ReplyBody::Empty));
        let acts = fakes.recorded.lock().unwrap();
        assert_eq!(acts.len(), recorded);
        if let Some(act) = acts.first() {
            assert_eq!(act.act.act(), ActivityRecordAct::SignOut);
            assert_eq!(act.door, ceyx_activity_log::record::Door::Server);
            assert_eq!(act.object, None);
        }
    }
}

#[test]
fn rol_7_1_con_15_4_a_sign_out_that_ended_the_session_is_recorded_through_the_browser() {
    for (signed_out, recorded) in [
        (
            SignedOut::Ended {
                sid: None,
                person: person(),
            },
            1,
        ),
        (SignedOut::NoSession, 0),
    ] {
        let fakes = Arc::new(SignOutFakes {
            signed_out: Ok(signed_out),
            provider: None,
            recorded: Mutex::new(Vec::new()),
            asked: Mutex::new(Vec::new()),
            failing: false,
        });
        let settings = SignOutSettings {
            issuer: ISSUER.to_owned(),
            client_id: "ceyx-web".to_owned(),
            public_address: "https://ceyx.example.com".to_owned(),
            accepts_logout_hint: true,
        };
        let handler = SignOutHandler::new(Arc::clone(&fakes) as _, vec![settings]);
        let reply = reply_of(&handler, request("/signout", &[], Vec::new()));
        assert_eq!(reply, answered(None));
        let acts = fakes.recorded.lock().unwrap();
        assert_eq!(acts.len(), recorded);
        if let Some(act) = acts.first() {
            assert_eq!(act.act.act(), ActivityRecordAct::SignOut);
            assert_eq!(act.door, ceyx_activity_log::record::Door::Browser);
            assert_eq!(
                act.request_id.as_str(),
                Uuid::from_u128(0x0193_a1b2_7c3d_7e4f_8a5b_6c7d_8e9f_0a21)
                    .hyphenated()
                    .to_string()
            );
        }
    }
}
