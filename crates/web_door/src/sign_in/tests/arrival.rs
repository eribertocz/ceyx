//! An arrival from another site (SGN-3.18, CON-45.2): the page once, and nothing started.

use super::{
    ID_TOKEN, Server, attempt_cleared, attempt_cookie, get, page_to, same_but_cookie_values,
    some_session_cookie, valid_return,
};

/// The headers of a top-level navigation from `site`.
fn navigation_from(site: &str) -> [(&'static str, &str); 2] {
    [("Sec-Fetch-Mode", "navigate"), ("Sec-Fetch-Site", site)]
}

#[tokio::test]
async fn con_45_2_a_navigation_from_another_site_without_the_session_cookie_gets_the_page_and_nothing_else()
 {
    for site in ["cross-site", "same-site"] {
        let server = Server::new(ID_TOKEN);
        let feed = server.feed().await;
        let routes = server.routes(&feed);

        let target = "/signin?place=%2Fd%2Fsales&x=1";
        let reply = get(&routes, target, &navigation_from(site)).await;

        assert_eq!(reply, page_to("/signin?place=%2Fd%2Fsales&amp;x=1"));
        assert_eq!(server.stored_attempts(), 0);
        assert!(server.provider.calls().is_empty());
    }
}

#[tokio::test]
async fn con_45_2_the_sign_in_starts_from_the_same_origin_from_none_and_without_the_header() {
    let same_origin = navigation_from("same-origin");
    let none = navigation_from("none");
    let without = [("Sec-Fetch-Mode", "navigate")];
    for headers in [&same_origin[..], &none[..], &without[..]] {
        let server = Server::new(ID_TOKEN);
        let feed = server.feed().await;
        let routes = server.routes(&feed);

        let reply = get(&routes, "/signin", headers).await;

        assert!(
            format!("{reply:?}").contains("ToIdentityProvider"),
            "{headers:?}"
        );
        assert_eq!(server.stored_attempts(), 1);
    }
}

#[tokio::test]
async fn con_45_2_a_navigation_from_another_site_with_the_session_cookie_starts_the_sign_in() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let cookie = format!("__Host-Http-ceyx-session={}", "66".repeat(32));
    let [mode, site] = navigation_from("cross-site");

    let reply = get(&routes, "/signin", &[mode, site, ("Cookie", &cookie)]).await;

    assert!(format!("{reply:?}").contains("ToIdentityProvider"));
}

#[tokio::test]
async fn sgn_3_18_an_arrival_from_another_site_gets_the_page_once_then_signs_in_with_no_loop() {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let target = "/signin?place=%2Fd%2Fsales";

    let first = get(&routes, target, &navigation_from("cross-site")).await;
    let second = get(&routes, target, &navigation_from("same-origin")).await;
    let cookie = attempt_cookie();
    let back = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;

    assert_eq!(first, page_to("/signin?place=%2Fd%2Fsales"));
    assert!(format!("{second:?}").contains("ToIdentityProvider"));
    let expected = page_to("/d/sales")
        .with_cookie(some_session_cookie())
        .with_cookie(attempt_cleared());
    assert!(same_but_cookie_values(&back, &expected), "{back:?}");
}
