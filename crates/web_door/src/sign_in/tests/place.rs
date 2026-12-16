//! The place asked for (SGN-3.3, CON-45.1): the query parameter `place` of `GET /signin`,
//! decoded once, kept with the attempt and reached after the return.

use super::super::query::parameter;
use super::{
    ID_TOKEN, Server, attempt_cleared, attempt_cookie, get, page_to, same_but_cookie_values,
    some_session_cookie, valid_return,
};

/// The path the return of an attempt started at `start` navigates to.
async fn kept_place(start: &str) -> String {
    let server = Server::new(ID_TOKEN);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, start, &[]).await;
    let cookie = attempt_cookie();
    let reply = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    for place in ["/d/sales", "/"] {
        let expected = page_to(place)
            .with_cookie(some_session_cookie())
            .with_cookie(attempt_cleared());
        if same_but_cookie_values(&reply, &expected) {
            return place.to_owned();
        }
    }
    panic!("the return navigates elsewhere: {reply:?}");
}

#[tokio::test]
async fn con_45_1_the_place_is_the_parameter_place_decoded_once() {
    assert_eq!(kept_place("/signin?place=%2Fd%2Fsales").await, "/d/sales");
    assert_eq!(
        kept_place("/signin?other=1&place=/d/sales").await,
        "/d/sales"
    );
}

#[tokio::test]
async fn con_45_1_a_place_absent_repeated_or_not_decodable_is_the_start() {
    for start in [
        "/signin",
        "/signin?place=%2Fd%2Fsales&place=%2Fd%2Fsales",
        "/signin?place=%ZZ",
    ] {
        assert_eq!(kept_place(start).await, "/", "{start}");
    }
}

#[tokio::test]
async fn sgn_3_3_a_place_that_names_another_server_is_kept_as_the_start() {
    let long = format!("/signin?place=/{}", "a".repeat(2_048));
    for start in [
        "/signin?place=//other.example/x",
        "/signin?place=/%5Cother",
        &long,
    ] {
        assert_eq!(kept_place(start).await, "/", "{start}");
    }
}

#[test]
fn con_45_1_a_value_is_decoded_once_only() {
    assert_eq!(
        parameter("/signin?place=%252Fd", "place").as_deref(),
        Some("%2Fd")
    );
    assert_eq!(parameter("/signin?place", "place").as_deref(), Some(""));
    assert_eq!(parameter("/signin?place=%2", "place"), None);
    assert_eq!(parameter("/signin?place=%FF", "place"), None);
    assert_eq!(parameter("/signin", "place"), None);
}
