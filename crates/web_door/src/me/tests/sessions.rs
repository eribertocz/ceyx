//! `GET /me/sessions` and `DELETE /me/sessions/{session}` (CON-44.1 to CON-44.4, SGN-4.6).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    Instant, SessionsContract, SessionsDocument, SessionsSession, SessionsSessionDevice,
    SessionsSessionKind, write_sessions,
};
use ceyx_http_server::{CookieName, Reply, ReplyBody, SetCookie, Status};

use super::{OTHER_SUBJECT, OpenSession, Opening, Server, reply_of, request};

/// `ceyx.sessions` of `sessions`, in canonical form.
fn sessions_bytes(sessions: Vec<SessionsSession>) -> Vec<u8> {
    let document = SessionsDocument {
        contract: SessionsContract::CeyxSessions,
        contract_version: "1.0.0".to_owned(),
        sessions,
    };
    canonical_bytes(&write_sessions(&document))
}

/// The answer 200 with `ceyx.sessions` of `sessions`.
fn sessions_reply(sessions: Vec<SessionsSession>) -> Reply {
    Reply::new(Status::Ok, ReplyBody::Json(sessions_bytes(sessions)))
}

/// The entry of `session`, on `device`, started and last used at `started` and `last_used`.
fn entry(
    session: &OpenSession,
    device: SessionsSessionDevice,
    (started, last_used): (&str, &str),
    current: bool,
) -> SessionsSession {
    SessionsSession {
        current,
        device,
        handle: session.handle.clone(),
        kind: SessionsSessionKind::Person,
        last_used: Instant::parse(last_used).unwrap(),
        started: Instant::parse(started).unwrap(),
    }
}

/// The phone of the person, started the evening before and last used at 22:03:59.
fn phone_opening() -> Opening<'static> {
    let mut phone = Opening::computer(0x32);
    phone.device = SessionsSessionDevice::Phone;
    phone.started = -(14 * 3_600 + 26 * 60 + 30);
    phone.used = -(11 * 3_600 + 37 * 60 + 31);
    phone
}

/// The computer of the person, started at 08:02:10 and last used at 09:41:30.
fn computer_opening() -> Opening<'static> {
    let mut computer = Opening::computer(0x31);
    computer.started = -(3_600 + 39 * 60 + 20);
    computer
}

/// The answer of `CYX_HTTP_ROUTE_NOT_FOUND` (CON-44.3).
fn not_found() -> Reply {
    Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND))
}

#[tokio::test]
async fn con_44_1_con_44_2_test_case_17_the_sessions_of_the_person_from_the_computer() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let phone = server.open(phone_opening()).await;
    let computer = server.open(computer_opening()).await;
    let mut someone_else = Opening::computer(0x33);
    someone_else.subject = OTHER_SUBJECT;
    server.open(someone_else).await;
    let list = request("GET", "/api/v1/me/sessions", Some(&computer.cookie), "");
    let reply = reply_of(&routes, list).await;
    let expected = sessions_reply(vec![
        entry(
            &computer,
            SessionsSessionDevice::Computer,
            ("2026-12-14T08:02:00.000Z", "2026-12-14T09:41:00.000Z"),
            true,
        ),
        entry(
            &phone,
            SessionsSessionDevice::Phone,
            ("2026-12-13T19:15:00.000Z", "2026-12-13T22:03:00.000Z"),
            false,
        ),
    ]);
    assert_eq!(reply, expected);
    let text = format!("{reply:?}");
    for absent in [
        "3131313131",
        "3232323232",
        "invented-access-token",
        "Cookie",
    ] {
        assert!(!text.contains(absent), "{absent}");
    }
}

#[tokio::test]
async fn sgn_4_6_con_44_3_test_case_18_ending_the_phone_from_the_computer() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let phone = server.open(phone_opening()).await;
    let computer = server.open(computer_opening()).await;
    let target = format!("/api/v1/me/sessions/{}", phone.handle);
    let end = request("DELETE", &target, Some(&computer.cookie), "");
    assert_eq!(
        reply_of(&routes, end).await,
        Reply::new(Status::NoContent, ReplyBody::Empty)
    );
    let from_phone = request("GET", "/api/v1/me", Some(&phone.cookie), "");
    assert_eq!(
        reply_of(&routes, from_phone).await,
        Reply::failure(Failure::new(ErrorCode::SIGN_SESSION_ENDED))
    );
    let list = request("GET", "/api/v1/me/sessions", Some(&computer.cookie), "");
    let only_computer = sessions_reply(vec![entry(
        &computer,
        SessionsSessionDevice::Computer,
        ("2026-12-14T08:02:00.000Z", "2026-12-14T09:41:00.000Z"),
        true,
    )]);
    assert_eq!(reply_of(&routes, list).await, only_computer);
    let again = request("DELETE", &target, Some(&computer.cookie), "");
    assert_eq!(reply_of(&routes, again).await, not_found());
}

#[tokio::test]
async fn con_44_3_test_case_19_another_persons_session_and_one_that_does_not_exist() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let computer = server.open(computer_opening()).await;
    let mut someone_else = Opening::computer(0x33);
    someone_else.subject = OTHER_SUBJECT;
    let other = server.open(someone_else).await;
    let upper = computer.handle.to_ascii_uppercase();
    for handle in [other.handle.as_str(), &"0".repeat(64), &upper, "abc"] {
        let target = format!("/api/v1/me/sessions/{handle}");
        let end = request("DELETE", &target, Some(&computer.cookie), "");
        assert_eq!(reply_of(&routes, end).await, not_found(), "{handle}");
    }
    let from_other = request("GET", "/api/v1/me/sessions", Some(&other.cookie), "");
    let still_live = sessions_reply(vec![entry(
        &other,
        SessionsSessionDevice::Computer,
        ("2026-12-14T09:41:00.000Z", "2026-12-14T09:41:00.000Z"),
        true,
    )]);
    assert_eq!(reply_of(&routes, from_other).await, still_live);
    let without_session = request(
        "DELETE",
        &format!("/api/v1/me/sessions/{}", other.handle),
        None,
        "",
    );
    assert_eq!(
        reply_of(&routes, without_session).await,
        Reply::failure(Failure::new(ErrorCode::SIGN_REQUIRED))
    );
}

#[tokio::test]
async fn con_44_3_test_case_29_ending_the_current_session_clears_its_cookie() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let computer = server.open(computer_opening()).await;
    let target = format!("/api/v1/me/sessions/{}", computer.handle);
    let end = request("DELETE", &target, Some(&computer.cookie), "");
    let cleared = Reply::new(Status::NoContent, ReplyBody::Empty)
        .with_cookie(SetCookie::Clear(CookieName::Session));
    assert_eq!(reply_of(&routes, end).await, cleared);
    let after = request("GET", "/api/v1/me/sessions", Some(&computer.cookie), "");
    assert_eq!(
        reply_of(&routes, after).await,
        Reply::failure(Failure::new(ErrorCode::SIGN_SESSION_ENDED))
    );
}

#[tokio::test]
async fn con_44_4_test_case_20_a_person_with_101_sessions_sees_the_100_used_last() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let mut opened = Vec::new();
    for byte in 1..=101_u8 {
        let mut opening = Opening::computer(byte);
        opening.started = -200 * 60;
        opening.used = (i128::from(byte) - 101) * 60;
        opened.push(server.open(opening).await);
    }
    let current = opened.last().unwrap();
    let list = request("GET", "/api/v1/me/sessions", Some(&current.cookie), "");
    let expected = opened
        .iter()
        .rev()
        .take(100)
        .enumerate()
        .map(|(index, session)| {
            let used = super::at_seconds(-i128::try_from(index).unwrap() * 60);
            let used = used.rfc3339().unwrap().replace(":30.000Z", ":00.000Z");
            entry(
                session,
                SessionsSessionDevice::Computer,
                ("2026-12-14T06:21:00.000Z", &used),
                index == 0,
            )
        })
        .collect::<Vec<_>>();
    let bytes = sessions_bytes(expected);
    assert!(bytes.len() <= 64 * 1_024);
    let expected = Reply::new(Status::Ok, ReplyBody::Json(bytes));
    assert_eq!(reply_of(&routes, list).await, expected);
}
