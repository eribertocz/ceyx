//! The tests of the handlers of `POST /signout` and `POST /backchannel-logout` (SGN-7.1,
//! SGN-7.2, CON-45.6, CON-45.7), over ports in memory.

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{
    CookieName, FoundRoute, Handler, InboundRequest, Reply, ReplyBody, RequestBody, RequestHead,
    RouteFound, SetCookie, Status,
};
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
}

impl SignOutPorts for SignOutFakes {
    fn end_session<'port>(
        &'port self,
        _: &'port RequestHead,
    ) -> SignOutFuture<'port, Result<SignedOut, Failure>> {
        Box::pin(std::future::ready(self.signed_out.clone()))
    }

    fn provider(&self) -> SignOutFuture<'_, Option<ProviderMetadata>> {
        Box::pin(std::future::ready(self.provider.clone()))
    }
}

/// The port of `POST /backchannel-logout`: what it answers, and the tokens it received.
struct BackChannelFakes {
    /// What it answers.
    answer: Result<BackChannelOutcome, Failure>,
    /// The tokens it received.
    received: Mutex<Vec<String>>,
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
        Box::pin(std::future::ready(self.answer))
    }
}

/// A request to `POST pattern` with `headers` and `body`.
fn request(pattern: &str, headers: &[(&str, &str)], body: Vec<u8>) -> InboundRequest {
    let table = route_table().unwrap();
    let route = match table.find("POST", pattern) {
        RouteFound::Route(route) => FoundRoute::Route(route.clone()),
        _ => panic!("no route {pattern}"),
    };
    InboundRequest {
        request_id: Uuid::from_u128(7),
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
        client_id: "ceyx-web".to_owned(),
        public_address: "https://ceyx.example.com".to_owned(),
        accepts_logout_hint: true,
    };
    let handler = SignOutHandler::new(
        Arc::new(SignOutFakes {
            signed_out,
            provider,
        }),
        settings,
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

/// The back-channel handler whose port answers `answer`, and the port.
fn back_channel(
    answer: Result<BackChannelOutcome, Failure>,
) -> (BackChannelHandler, Arc<BackChannelFakes>) {
    let fakes = Arc::new(BackChannelFakes {
        answer,
        received: Mutex::new(Vec::new()),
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
        BackChannelOutcome::Ended { sessions: 1 },
        BackChannelOutcome::AlreadySeen,
        BackChannelOutcome::Ended { sessions: 0 },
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
        let (handler, fakes) = back_channel(Ok(BackChannelOutcome::Ended { sessions: 1 }));
        assert_eq!(posted(&handler, &headers, &body), token_invalid(), "{name}");
        assert!(fakes.received.lock().unwrap().is_empty(), "{name}");
    }
}

#[test]
fn con_45_7_the_form_is_decoded_and_may_reach_16_kib_with_its_name() {
    let (handler, fakes) = back_channel(Ok(BackChannelOutcome::Ended { sessions: 1 }));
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
