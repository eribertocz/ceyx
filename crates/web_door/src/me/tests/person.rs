//! `GET /me`: the record with its state, and a person with no record (CON-46.1, CON-46.5,
//! CON-19.1, CON-19.8).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    Date, PersonContract, PersonDocument, PersonPersonIdentity, PersonPreferences,
    PersonPreferencesTheme, SessionsSessionDevice,
};
use ceyx_http_server::Reply;
use ceyx_roles::Role;

use super::{ISSUER, Opening, SUBJECT, Server, record_reply, reply_of, request};

/// The record sign-in would write for the person of [`SUBJECT`] signed in on `day`.
pub(super) fn first_record(day: &str) -> PersonDocument {
    PersonDocument {
        contract: PersonContract::CeyxPerson,
        contract_version: "1.0.0".to_owned(),
        email: None,
        favorites: None,
        id: PersonPersonIdentity {
            issuer: ISSUER.to_owned(),
            subject: SUBJECT.to_owned(),
        },
        last_sign_in: Date::parse(day).unwrap(),
        name: None,
        pinned: None,
        preferences: PersonPreferences {
            default_navigation: None,
            density: None,
            editor: None,
            formats: None,
            high_contrast: None,
            language: None,
            navigation: None,
            patterns: None,
            reduced_motion: None,
            shortcuts: None,
            side_bar: None,
            theme: None,
        },
        recent: None,
    }
}

/// The body of a change on `on` whose preferences are `preferences`, as JSON members.
pub(super) fn change_body(on: u64, preferences: &str, more: &str) -> String {
    format!(
        "{{\"contract\":\"ceyx.person_change\",\"contract_version\":\"1.0.0\",\"on\":{on},\
         \"person\":{{\"contract\":\"ceyx.person\",\"contract_version\":\"1.0.0\",\
         \"id\":{{\"issuer\":\"{ISSUER}\",\"subject\":\"{SUBJECT}\"}},\
         \"last_sign_in\":\"2026-07-01\",\"preferences\":{{{preferences}}}{more}}}}}"
    )
}

#[tokio::test]
async fn con_46_5_test_case_28_a_person_with_no_record_reads_the_record_of_sign_in() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let mut opening = Opening::computer(0x31);
    opening.started = -36 * 3_600;
    let session = server.open(opening).await;
    let reply = reply_of(
        &routes,
        request("GET", "/api/v1/me", Some(&session.cookie), ""),
    )
    .await;
    assert_eq!(reply, record_reply(&first_record("2026-12-12"), 0));
    assert_eq!(server.stored().await, (None, 0));
}

#[tokio::test]
async fn con_46_1_test_case_21_the_state_read_is_the_step_of_the_sequence() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    let get = || request("GET", "/api/v1/me", Some(&session.cookie), "");
    let first = first_record("2026-12-14");
    assert_eq!(reply_of(&routes, get()).await, record_reply(&first, 0));
    let change = request(
        "PATCH",
        "/api/v1/me",
        Some(&session.cookie),
        &change_body(0, "\"theme\":\"dark\"", ""),
    );
    let mut changed = first;
    changed.preferences.theme = Some(PersonPreferencesTheme::Dark);
    assert_eq!(reply_of(&routes, change).await, record_reply(&changed, 1));
    assert_eq!(reply_of(&routes, get()).await, record_reply(&changed, 1));
    assert_eq!(server.stored().await, (Some(changed), 1));
}

#[tokio::test]
async fn con_46_1_a_request_without_a_valid_session_is_not_signed_in() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let unknown = format!("__Host-Http-ceyx-session={}", "ab".repeat(32));
    for cookie in [None, Some(unknown.as_str())] {
        for method in ["GET", "PATCH"] {
            let reply = reply_of(&routes, request(method, "/api/v1/me", cookie, "{}")).await;
            assert_eq!(
                reply,
                Reply::failure(Failure::new(ErrorCode::SIGN_REQUIRED))
            );
        }
    }
    assert_eq!(server.stored().await, (None, 0));
}

#[tokio::test]
async fn con_19_8_test_case_12_sign_in_on_a_second_device_reads_the_same_preferences() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let computer = server.open(Opening::computer(0x31)).await;
    let mut phone = Opening::computer(0x32);
    phone.device = SessionsSessionDevice::Phone;
    phone.started = 60;
    let phone = server.open(phone).await;
    let change = change_body(0, "\"theme\":\"dark\",\"patterns\":true", "");
    let patch = request("PATCH", "/api/v1/me", Some(&computer.cookie), &change);
    let changed = reply_of(&routes, patch).await;
    for cookie in [&computer.cookie, &phone.cookie] {
        let reply = reply_of(&routes, request("GET", "/api/v1/me", Some(cookie), "")).await;
        assert_eq!(reply, changed);
    }
}

#[tokio::test]
async fn con_19_1_test_case_1_the_record_decides_no_role() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let reader = server.open(Opening::computer(0x31)).await;
    let mut administrator = Opening::computer(0x32);
    administrator.role = Role::Administrator;
    let administrator = server.open(administrator).await;
    let patch = request(
        "PATCH",
        "/api/v1/me",
        Some(&reader.cookie),
        &change_body(0, "", ""),
    );
    let read_by_reader = reply_of(&routes, patch).await;
    let (stored, _) = server.stored().await;
    let read = request("GET", "/api/v1/me", Some(&administrator.cookie), "");
    assert_eq!(reply_of(&routes, read).await, read_by_reader);
    let text = format!("{:?}", stored.unwrap());
    for absent in ["role", "Reader", "Administrator", "groups", "everyone"] {
        assert!(!text.contains(absent), "{absent}");
    }
}
