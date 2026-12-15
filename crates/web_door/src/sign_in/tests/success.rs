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
    assert!(debug.ends_with("cookies: [Set(Session, CookieValue(..)), Clear(SignInAttempt)] }"));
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
