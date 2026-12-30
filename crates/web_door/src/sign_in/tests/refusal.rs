//! A return that fails (SGN-3.2, SGN-3.5, SGN-3.8, CON-45.4, CON-45.5): the page of the code,
//! the attempt cookie cleared, no session, and one log line.

use std::sync::{Arc, Mutex};

use tracing::Dispatch;
use tracing::subscriber::NoSubscriber;

use super::fakes::{Collector, Events};
use super::{
    ID_TOKEN, ID_TOKEN_WITHOUT_ROLE, REQUEST_ID, Server, attempt_cleared, attempt_cookie,
    failure_page_of, get, valid_return,
};

/// The fields of the events written while `body` runs.
pub(super) async fn events_of(body: impl Future<Output = ()>) -> Vec<Vec<(String, String)>> {
    let events: Events = Arc::new(Mutex::new(Vec::new()));
    // A callsite seen for the first time computes its interest from the dispatchers alive. While
    // only one is alive, `tracing-core` asks the default of the registering thread instead: a
    // test on another thread, with no subscriber, would fix the interest "never" on a callsite
    // this test is about to use, and its line would never reach the `Collector`. A second
    // dispatcher, alive while the `Collector` is, makes every registration ask both.
    let _second = Dispatch::new(NoSubscriber::default());
    let guard = tracing::subscriber::set_default(Collector(Arc::clone(&events)));
    body.await;
    drop(guard);
    events.lock().unwrap().clone()
}

#[tokio::test]
async fn sgn_3_2_sgn_3_5_a_valid_answer_in_a_browser_that_did_not_start_the_attempt_is_refused() {
    let other_cookie = format!("__Host-ceyx-signin={}", "55".repeat(32));
    for headers in [vec![], vec![("Cookie", other_cookie.as_str())]] {
        let server = Server::new(ID_TOKEN);
        let feed = server.feed().await;
        let routes = server.routes(&feed);
        let _ = get(&routes, "/signin", &[]).await;

        let reply = get(&routes, &valid_return(), &headers).await;

        let expected = failure_page_of("CYX_SIGN_FAILED").with_cookie(attempt_cleared());
        assert_eq!(reply, expected);
        assert!(
            server
                .index
                .of_sid("provider-session-1")
                .unwrap()
                .is_empty()
        );
    }
}

#[tokio::test]
async fn con_45_4_a_return_with_an_unknown_state_clears_the_attempt_cookie() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let cookie = attempt_cookie();

    let reply = get(
        &routes,
        "/signin/return?state=unknown",
        &[("Cookie", &cookie)],
    )
    .await;

    assert!(format!("{reply:?}").contains("cookies: [Clear(SignInAttempt)],"));
}

#[tokio::test]
async fn con_43_4_a_person_in_no_configured_group_reaches_the_screen_no_role() {
    let server = Server::new(ID_TOKEN_WITHOUT_ROLE);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;

    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;

    let expected = failure_page_of("CYX_SIGN_NO_ROLE").with_cookie(attempt_cleared());
    assert_eq!(reply, expected);
}

#[tokio::test]
async fn con_45_5_a_return_refused_for_an_unknown_state_writes_one_information_line_named_by_its_refusal()
 {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let cookie = attempt_cookie();
    let target = "/signin/return?state=secret-state-value&code=secret-code-value";

    let events = events_of(async {
        let _ = get(&routes, target, &[("Cookie", &cookie)]).await;
    })
    .await;

    let line = vec![
        ("level".to_owned(), "INFO".to_owned()),
        (
            "event".to_owned(),
            "sign_in_refused.state_unknown".to_owned(),
        ),
        ("code".to_owned(), "CYX_SIGN_FAILED".to_owned()),
        ("request_id".to_owned(), REQUEST_ID.to_string()),
    ];
    assert_eq!(events, vec![line]);
}

#[tokio::test]
async fn con_45_5_the_line_names_the_failed_check_of_the_id_token() {
    let server = Server::new("not-a-token");
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;
    let cookie = attempt_cookie();

    let events = events_of(async {
        let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    })
    .await;

    let names: Vec<_> = events
        .iter()
        .flatten()
        .filter(|(name, _)| name == "event")
        .map(|(_, event)| event.as_str())
        .collect();
    assert_eq!(names, ["sign_in_refused.size_and_form"]);
}

#[tokio::test]
async fn con_15_9_every_refused_return_is_counted_without_a_session_and_never_recorded() {
    for (id_token, cookie) in [
        (ID_TOKEN, None),
        (ID_TOKEN_WITHOUT_ROLE, Some(attempt_cookie())),
    ] {
        let server = Server::new(id_token);
        let feed = server.feed().await;
        let routes = server.routes(&feed);
        let _ = get(&routes, "/signin", &[]).await;
        let headers: Vec<(&str, &str)> = cookie
            .iter()
            .map(|cookie| ("Cookie", cookie.as_str()))
            .collect();

        let _ = get(&routes, &valid_return(), &headers).await;

        assert_eq!(server.refusals.count(), 1);
        assert!(server.recording.acts.lock().unwrap().is_empty());
    }
}
