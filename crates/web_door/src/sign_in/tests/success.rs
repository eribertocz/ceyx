//! A sign-in that succeeds (SGN-3.18, CON-45.4): the page of Ceyx with status 200 that
//! navigates to the kept path, the session cookie set and the attempt cookie cleared.

use super::{
    ID_TOKEN, Server, attempt_cleared, attempt_cookie, get, page_to, same_but_cookie_values,
    some_session_cookie, valid_return,
};

#[tokio::test]
async fn sgn_3_18_the_return_answers_a_page_of_ceyx_that_navigates_to_the_kept_path_with_the_session()
 {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin?place=%2Fd%2Fsales", &[]).await;

    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;

    let expected = page_to("/d/sales")
        .with_cookie(some_session_cookie())
        .with_cookie(attempt_cleared());
    assert!(same_but_cookie_values(&reply, &expected), "{reply:?}");
    assert_eq!(server.index.of_sid("provider-session-1").unwrap().len(), 1);
}

#[tokio::test]
async fn con_45_4_a_successful_return_clears_the_attempt_cookie() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;

    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;

    let debug = format!("{reply:?}");
    assert!(debug.contains("cookies: [Set(Session, CookieValue(..)), Clear(SignInAttempt)],"));
}

#[tokio::test]
async fn sgn_3_18_the_session_cookie_is_the_session_cookie_never_the_attempt_cookie() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;

    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;

    assert!(format!("{reply:?}").contains("Set(Session, "));
    assert!(!format!("{reply:?}").contains("Set(SignInAttempt, "));
}

#[tokio::test]
async fn rol_7_1_con_15_4_a_sign_in_is_recorded_once_through_the_browser_before_it_is_answered() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;
    assert!(server.recording.acts.lock().unwrap().is_empty());
    let cookie = attempt_cookie();
    let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    let acts = server.recording.acts.lock().unwrap();
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0].act, ceyx_activity_log::record::RecordedAct::SignIn);
    assert_eq!(acts[0].door, ceyx_activity_log::record::Door::Browser);
    assert_eq!(acts[0].object, None);
    assert_eq!(acts[0].change, ceyx_activity_log::record::Change::default());
}

#[tokio::test]
async fn con_15_4_a_sign_in_whose_record_cannot_be_written_ends_its_session() {
    let server = Server::new(ID_TOKEN);
    server
        .recording
        .failing
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;
    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    let expected = super::failure_page_of("CYX_ACT_UNAVAILABLE").with_cookie(attempt_cleared());
    assert_eq!(reply, expected);
    assert_eq!(server.index.of_sid("provider-session-1").unwrap().len(), 0);
    assert_eq!(server.refusals.count(), 0);
}

#[tokio::test]
async fn con_15_9_a_return_that_signs_in_is_not_counted_as_a_refusal() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;
    let cookie = attempt_cookie();
    let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    assert_eq!(server.refusals.count(), 0);
}

#[tokio::test]
async fn rel_4_9_adm_6_11_a_sign_in_is_counted_once_with_its_outcome_at_its_return() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin", &[]).await;
    assert!(server.refusals.1.lock().unwrap().is_empty());
    let cookie = attempt_cookie();
    let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    assert_eq!(*server.refusals.1.lock().unwrap(), ["ok"]);
    // The same answer used again is refused.
    let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    assert_eq!(*server.refusals.1.lock().unwrap(), ["ok", "not_signed_in"]);
}
