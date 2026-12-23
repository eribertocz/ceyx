//! After the server wrote "leaving", no request writes its feed (ADM-7.14, STO-7.8): every route
//! that needs it answers `CYX_STO_UNAVAILABLE`, and the back channel of sign-out reads the
//! issuer before it refuses a token that is not one.

use ceyx_http_server::RequestHead;
use ceyx_sign_in::attempt::SecretText;
use ceyx_web_door::sign_out::{BackChannelPorts, SignOutPorts};

use super::door::{TOKEN_ISSUER, answer, door, get};
use crate::server::handlers::ServerPorts;
use crate::server::shared::Shared;

/// Runs `future` to its end on a runtime of its own.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

/// Takes the feed of `shared`, as stopping does once "leaving" is written.
fn leave(shared: &Shared) {
    block_on(async { shared.feed.write().await.take() });
}

/// A head with no cookie.
fn head() -> RequestHead {
    RequestHead {
        method: "GET".to_owned(),
        target: "/".to_owned(),
        headers: Vec::new(),
    }
}

#[test]
fn adm_7_14_after_leaving_every_route_of_the_feed_answers_unavailable() {
    let (door, shared, _) = door("feed-left-routes");
    leave(shared);
    for target in ["/signin", "/api/v1/me", "/api/v1/capabilities"] {
        let reply = format!(
            "{:?}",
            answer(&door, get(target, &[("Ceyx-Request", "auto")]))
        );
        assert!(reply.contains("STO_UNAVAILABLE"), "{target}: {reply}");
    }
    let ports = ServerPorts(shared);
    let ended = block_on(ports.end_session(&head()));
    assert!(
        format!("{ended:?}").contains("STO_UNAVAILABLE"),
        "{ended:?}"
    );
    let back_channel = block_on(ports.sign_out(SecretText::new("not-a-token".to_owned())));
    assert!(
        format!("{back_channel:?}").contains("STO_UNAVAILABLE"),
        "{back_channel:?}"
    );
}

#[test]
fn adm_7_14_a_logout_token_that_is_not_one_is_refused_while_the_feed_is_held() {
    let (_, shared, _) = door("feed-held-back-channel");
    let ports = ServerPorts(shared);
    let outcome = block_on(ports.sign_out(SecretText::new("not-a-token".to_owned())));
    assert!(
        !format!("{outcome:?}").contains("STO_UNAVAILABLE"),
        "{outcome:?}"
    );
    assert!(block_on(ports.provider(TOKEN_ISSUER)).is_some());
}
