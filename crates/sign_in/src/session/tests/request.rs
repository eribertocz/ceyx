//! The checks of every request on a session (SGN-4.1, SGN-4.2, SGN-4.5, SGN-4.10; test cases
//! 12, 13, 24, 29 and 63).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{HttpMethod, ReleaseVersion, Route, RouteTable, check};
use ceyx_storage::session::HeldSessions;
use uuid::Uuid;

use super::{Setup, cookie_of, own_origin, request, with_cookie};

/// The code of `failure`.
fn code(failure: &Failure) -> &'static str {
    failure.code_text()
}

#[tokio::test]
async fn sgn_4_5_a_request_on_a_live_session_is_valid() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let session = setup
        .sessions()
        .of_request(
            &mut feed,
            &mut memory,
            &with_cookie(&cookie_of(&created), "auto"),
        )
        .await
        .unwrap();
    assert_eq!(session.record(), created.session.record());
}

#[tokio::test]
async fn sgn_4_5_a_step_that_does_not_open_ended_and_an_unknown_identifier_required() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let sequence = created.session.sequence().unwrap();
    let name = sequence
        .step_object(ceyx_storage::sequence::StepNumber::FIRST)
        .unwrap();
    let mut damaged = setup.store.objects()[name.as_str()].clone();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    setup.store.put(name.as_str(), damaged);
    let mut fresh = HeldSessions::new();
    let sessions = setup.sessions();
    let ended = sessions
        .of_request(&mut feed, &mut fresh, &with_cookie(&cookie, "act"))
        .await
        .unwrap_err();
    assert_eq!(code(&ended), ErrorCode::SIGN_SESSION_ENDED.as_str());
    let unknown = "ab".repeat(32);
    let required = sessions
        .of_request(&mut feed, &mut fresh, &with_cookie(&unknown, "act"))
        .await
        .unwrap_err();
    assert_eq!(code(&required), ErrorCode::SIGN_REQUIRED.as_str());
    let without = sessions
        .of_request(&mut feed, &mut fresh, &request("/api/v1/sessions", &[]))
        .await
        .unwrap_err();
    assert_eq!(code(&without), ErrorCode::SIGN_REQUIRED.as_str());
}

#[tokio::test]
async fn sgn_4_1_an_identifier_in_the_address_or_a_header_is_ignored() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let sessions = setup.sessions();
    let in_address = request(&format!("/api/v1/sessions?session={cookie}"), &[]);
    let in_header = request(
        "/api/v1/sessions",
        &[
            ("Ceyx-Session", &cookie),
            ("Authorization", &format!("Bearer {cookie}")),
        ],
    );
    let other_cookie = request(
        "/api/v1/sessions",
        &[("Cookie", &format!("session={cookie}"))],
    );
    for head in [in_address, in_header, other_cookie] {
        let refused = sessions
            .of_request(&mut feed, &mut memory, &head)
            .await
            .unwrap_err();
        assert_eq!(code(&refused), ErrorCode::SIGN_REQUIRED.as_str());
    }
}

#[tokio::test]
async fn sgn_4_5_a_session_cookie_sent_from_another_site_is_refused() {
    let table = RouteTable::new(
        vec![
            Route::new(
                HttpMethod::Get,
                "/api/v1/sessions",
                ReleaseVersion::new(0, 1, 0),
            )
            .unwrap(),
        ],
        ReleaseVersion::new(0, 1, 0),
    )
    .unwrap();
    let cookie = format!("__Host-Http-ceyx-session={}", "ab".repeat(32));
    let from_here = with_cookie(&"ab".repeat(32), "act");
    assert!(check(&table, &from_here, own_origin(), Uuid::nil()).is_ok());
    let other_origin = request(
        "/api/v1/sessions",
        &[
            ("Cookie", &cookie),
            ("Origin", "https://other.example.test"),
        ],
    );
    let other_site = request(
        "/api/v1/sessions",
        &[("Cookie", &cookie), ("Sec-Fetch-Site", "cross-site")],
    );
    for head in [other_origin, other_site] {
        let answer = check(&table, &head, own_origin(), Uuid::nil()).unwrap_err();
        let body = String::from_utf8(answer.body).unwrap();
        assert!(body.contains(ErrorCode::HTTP_ORIGIN.as_str()), "{body}");
    }
}

#[tokio::test]
async fn sgn_4_2_a_step_copied_under_another_session_does_not_open_and_ends_it() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let first = setup.create(&mut feed, &mut memory).await;
    let second = setup.create(&mut feed, &mut memory).await;
    let first_step = ceyx_storage::sequence::StepNumber::FIRST;
    let from = first
        .session
        .sequence()
        .unwrap()
        .step_object(first_step)
        .unwrap();
    let to = second
        .session
        .sequence()
        .unwrap()
        .step_object(first_step)
        .unwrap();
    let copied = setup.store.objects()[from.as_str()].clone();
    setup.store.put(to.as_str(), copied);
    let mut fresh = HeldSessions::new();
    let sessions = setup.sessions();
    let ended = sessions
        .of_request(
            &mut feed,
            &mut fresh,
            &with_cookie(&cookie_of(&second), "auto"),
        )
        .await
        .unwrap_err();
    assert_eq!(code(&ended), ErrorCode::SIGN_SESSION_ENDED.as_str());
    sessions
        .of_request(
            &mut feed,
            &mut fresh,
            &with_cookie(&cookie_of(&first), "auto"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn sgn_4_10_a_held_session_makes_no_storage_request_and_a_first_sight_at_most_3() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let head = with_cookie(&cookie_of(&created), "auto");
    let sessions = setup.sessions();
    setup.store.take_requests();
    for _ in 0..1_000 {
        sessions
            .of_request(&mut feed, &mut memory, &head)
            .await
            .unwrap();
    }
    assert_eq!(setup.store.take_requests(), 0);
    let mut other_server = HeldSessions::new();
    sessions
        .of_request(&mut feed, &mut other_server, &head)
        .await
        .unwrap();
    assert!(setup.store.take_requests() <= 3);
    sessions
        .of_request(&mut feed, &mut other_server, &head)
        .await
        .unwrap();
    assert_eq!(setup.store.take_requests(), 0);
}

#[tokio::test]
async fn sgn_4_10_a_held_session_is_read_again_after_5_minutes() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let head = with_cookie(&cookie_of(&created), "auto");
    let sessions = setup.sessions();
    setup.store.take_requests();
    setup.clock.advance(std::time::Duration::from_secs(299));
    sessions
        .of_request(&mut feed, &mut memory, &head)
        .await
        .unwrap();
    assert_eq!(setup.store.take_requests(), 0);
    setup.clock.advance(std::time::Duration::from_secs(1));
    sessions
        .of_request(&mut feed, &mut memory, &head)
        .await
        .unwrap();
    assert!(setup.store.take_requests() > 0);
}
