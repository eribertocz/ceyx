//! `GET /signin`: the start of an attempt, and its failures as the page of CON-43.4 (SGN-3.5,
//! SGN-3.19).

use ceyx_sign_in::attempt::StartLimits;

use super::fakes::FakeProvider;
use super::{
    AUTHORIZATION, DISCOVERY, KEYS_ADDRESS, REQUEST_ID, STATE, Server, discovery_document, get,
    key_set, page_to,
};

#[tokio::test]
async fn sgn_3_2_a_start_sends_the_person_to_the_provider_with_the_attempt_cookie() {
    let server = Server::new(super::ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);

    let reply = format!("{:?}", get(&routes, "/signin", &[]).await);

    let redirect = format!("Ok(ToIdentityProvider(RedirectAddress(\"{AUTHORIZATION}?");
    assert!(reply.contains(&redirect), "{reply}");
    assert!(reply.contains(&format!("state={STATE}&")), "{reply}");
    assert!(
        reply.contains("cookies: [Set(SignInAttempt, CookieValue(..))]"),
        "{reply}"
    );
    assert_eq!(server.stored_attempts(), 1);
}

#[tokio::test]
async fn con_43_4_a_start_over_the_limit_answers_the_page_of_too_many_attempts_with_the_wait() {
    let provider = FakeProvider::default();
    provider.answer(DISCOVERY, 200, &discovery_document());
    provider.answer(KEYS_ADDRESS, 200, &key_set());
    let server = Server::with_provider(provider, StartLimits::new(1, 10_000));
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;

    let reply = get(&routes, "/signin", &[]).await;

    assert_eq!(
        reply,
        page_to(&format!(
            "/#signin?code=CYX_SIGN_TOO_MANY_ATTEMPTS&amp;request={REQUEST_ID}&amp;retry=60"
        ))
    );
    assert_eq!(server.stored_attempts(), 1);
}

#[tokio::test]
async fn con_43_4_a_start_whose_provider_cannot_be_read_answers_the_page_of_provider_unavailable() {
    let server = Server::with_provider(FakeProvider::default(), StartLimits::new(20, 10_000));
    let feed = server.feed().await;
    let routes = server.routes(&feed);

    let reply = get(&routes, "/signin", &[]).await;

    assert_eq!(
        reply,
        page_to(&format!(
            "/#signin?code=CYX_SIGN_PROVIDER_UNAVAILABLE&amp;request={REQUEST_ID}"
        ))
    );
    assert_eq!(server.stored_attempts(), 0);
    // ADM-6.11: the sign-in ended here.
    assert_eq!(*server.refusals.1.lock().unwrap(), ["unavailable"]);
}
