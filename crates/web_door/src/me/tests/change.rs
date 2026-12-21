//! `PATCH /me`: what a change takes, its defaults, its state and the order of its findings
//! (CON-46.2 to CON-46.4, CON-19.6, CON-19.9, CON-19.11, DSG-4.12).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Rejection,
    read_document,
};
use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    Language, PersonDocument, PersonPreferencesLanguage, PersonPreferencesTheme, read_person,
    read_person_change,
};
use ceyx_http_server::Reply;
use ceyx_index::session::SessionPerson;
use ceyx_storage::person::change_person;
use ceyx_storage::sequence::StepWriter;

use super::person::{change_body, first_record};
use super::{ISSUER, Opening, SUBJECT, Server, record_reply, reply_of, request};
use crate::me::record::person_sequence;

/// The example of `ceyx.person` with preferences and recents, of the person of [`SUBJECT`].
fn example_record() -> PersonDocument {
    let text = include_str!(
        "../../../../../contracts/examples/ceyx.person/with_preferences_and_recents.json"
    )
    .replace("a1b2c3d4-person-0001", SUBJECT);
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(262_144).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        text.as_bytes(),
        ContractName::Person,
        &versions,
        limits,
        &|_| true,
    )
    .unwrap();
    read_person(&read).unwrap()
}

impl Server {
    /// Stores `record` as the first record of the person of [`SUBJECT`].
    async fn store_record(&self, record: &PersonDocument) {
        let writer = StepWriter {
            store: &self.store,
            clock: &self.clock,
            randomness: &self.randomness,
            server: ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-0000000000aa")
                .unwrap(),
        };
        let person = SessionPerson::new(ISSUER.to_owned(), SUBJECT.to_owned());
        let sequence = person_sequence(&person).unwrap();
        let held = ceyx_storage::person::read_person(&self.store, &sequence)
            .await
            .unwrap();
        change_person(&writer, &sequence, &held, record)
            .await
            .unwrap();
    }
}

/// The rejection strict reading gives the change `body`.
fn rejection_of(body: &str) -> Rejection {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(4 * 1_024 * 1_024).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    match read_document(
        body.as_bytes(),
        ContractName::PersonChange,
        &versions,
        limits,
        &|_| true,
    ) {
        Err(rejection) => rejection,
        Ok(read) => read_person_change(&read).unwrap_err(),
    }
}

/// The places of the findings of `rejection`.
fn places_of(rejection: &Rejection) -> Vec<String> {
    rejection
        .findings()
        .as_slice()
        .iter()
        .map(|finding| finding.place().as_str().to_owned())
        .collect()
}

/// The answer of `code`.
fn failure(code: ErrorCode) -> Reply {
    Reply::failure(Failure::new(code))
}

/// `count` invented identifiers, as the JSON items of a list.
fn identifiers(count: usize) -> String {
    (0..count)
        .map(|index| format!("\"d_item_{index}\""))
        .collect::<Vec<_>>()
        .join(",")
}

/// Sends each change of `bodies` on the session of the person of [`SUBJECT`] and checks its
/// answer, and that nothing was stored.
async fn refused(bodies: &[(String, Reply)]) {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    for (body, expected) in bodies {
        let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), body);
        assert_eq!(&reply_of(&routes, patch).await, expected, "{body}");
    }
    assert_eq!(server.stored().await, (None, 0));
}

#[tokio::test]
async fn con_46_2_test_case_22_only_preferences_favorites_and_pinned_are_taken() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    let stored = example_record();
    server.store_record(&stored).await;
    let body = change_body(
        1,
        "\"theme\":\"light\"",
        ",\"name\":\"Another Name\",\"favorites\":[\"f_finance\"],\"recent\":[{\"id\":\
         \"d_new_one\",\"current_visit\":{\"at\":\"2026-12-14T09:00:00Z\",\"publication\":\
         \"sha256:3333333333333333333333333333333333333333333333333333333333333333\"}}]",
    );
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &body);
    let mut expected = stored.clone();
    expected.preferences = first_record("2026-12-14").preferences;
    expected.preferences.theme = Some(PersonPreferencesTheme::Light);
    let sent = Identifier::parse("f_finance").unwrap();
    let mut favorites = vec![sent.clone()];
    let unseen = stored.favorites.clone().unwrap_or_default();
    favorites.extend(unseen.into_iter().filter(|kept| *kept != sent));
    expected.favorites = Some(favorites);
    let mut received = expected.clone();
    (received.favorites, received.pinned, received.recent) = (None, None, None);
    assert_eq!(reply_of(&routes, patch).await, record_reply(&received, 2));
    assert_eq!(server.stored().await, (Some(expected), 2));
}

#[tokio::test]
async fn con_46_2_test_case_23_a_body_of_another_contract_answers_its_findings() {
    let of_person = change_body(0, "", "").replacen("ceyx.person_change", "ceyx.person", 1);
    let rejection = rejection_of(&of_person);
    assert!(
        places_of(&rejection)
            .iter()
            .all(|place| !place.starts_with("/person/"))
    );
    refused(&[
        (of_person, Reply::rejection(rejection)),
        (
            change_body(0, "\"theme\":\"sepia\"", ""),
            failure(ErrorCode::PERSON_PREFERENCE_INVALID),
        ),
    ])
    .await;
}

#[tokio::test]
async fn con_46_2_test_case_26_the_findings_answer_in_their_order() {
    let wrong_recent = change_body(0, "\"theme\":\"sepia\"", ",\"recent\":[{\"id\":\"d_one\"}]");
    let rejection = rejection_of(&wrong_recent);
    let places = places_of(&rejection);
    assert!(
        places
            .iter()
            .any(|place| place == "/person/preferences/theme")
    );
    assert!(
        places
            .iter()
            .any(|place| place.starts_with("/person/recent/0"))
    );
    let not_an_id = change_body(0, "", ",\"favorites\":[\"Not An Id\"]");
    let not_an_id_rejection = rejection_of(&not_an_id);
    let too_many = change_body(
        0,
        "\"theme\":\"sepia\"",
        &format!(",\"favorites\":[{}]", identifiers(501)),
    );
    let navigation = (0..201)
        .map(|index| format!("\"d_item_{index}\":\"pages\""))
        .collect::<Vec<_>>()
        .join(",");
    refused(&[
        (wrong_recent, Reply::rejection(rejection)),
        (not_an_id, Reply::rejection(not_an_id_rejection)),
        (too_many, failure(ErrorCode::PERSON_TOO_MANY)),
        (
            change_body(0, &format!("\"navigation\":{{{navigation}}}"), ""),
            failure(ErrorCode::PERSON_TOO_MANY),
        ),
        (
            change_body(0, "\"theme\":\"sepia\"", ""),
            failure(ErrorCode::PERSON_PREFERENCE_INVALID),
        ),
    ])
    .await;
}

#[tokio::test]
async fn con_46_2_more_entries_than_allowed_in_a_map_or_a_list_of_preferences_are_too_many() {
    let entries = |value: &str| {
        (0..201)
            .map(|index| format!("\"d_item_{index}\":{value}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let tabs = format!("\"pinned_tabs\":[{}]", identifiers(11));
    refused(&[
        (
            change_body(
                0,
                &format!("\"shortcuts\":{{\"map\":{{{}}}}}", entries("\"off\"")),
                "",
            ),
            failure(ErrorCode::PERSON_TOO_MANY),
        ),
        (
            change_body(
                0,
                &format!("\"side_bar\":{{\"dashboards\":{{{}}}}}", entries("{}")),
                "",
            ),
            failure(ErrorCode::PERSON_TOO_MANY),
        ),
        (
            change_body(
                0,
                &format!("\"side_bar\":{{\"dashboards\":{{\"d_one\":{{{tabs}}}}}}}"),
                "",
            ),
            failure(ErrorCode::PERSON_TOO_MANY),
        ),
    ])
    .await;
}

#[tokio::test]
async fn con_19_11_test_case_16_a_refused_preference_and_too_many_favorites() {
    refused(&[
        (
            change_body(0, "\"theme\":\"sepia\"", ""),
            failure(ErrorCode::PERSON_PREFERENCE_INVALID),
        ),
        (
            change_body(0, "", &format!(",\"favorites\":[{}]", identifiers(501))),
            failure(ErrorCode::PERSON_TOO_MANY),
        ),
        (
            change_body(0, "", &format!(",\"pinned\":[{}]", identifiers(21))),
            failure(ErrorCode::PERSON_TOO_MANY),
        ),
    ])
    .await;
}

#[tokio::test]
async fn con_19_6_test_case_5_dsg_4_12_test_case_30_formats_outside_the_closed_list() {
    refused(&[
        (
            change_body(0, "\"formats\":\"fr-FR\"", ""),
            failure(ErrorCode::PERSON_PREFERENCE_INVALID),
        ),
        (
            change_body(0, "\"reduced_motion\":\"off\"", ""),
            failure(ErrorCode::PERSON_PREFERENCE_INVALID),
        ),
        (
            change_body(0, "\"side_bar\":{\"width\":600}", ""),
            failure(ErrorCode::PERSON_PREFERENCE_INVALID),
        ),
    ])
    .await;
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    let body = change_body(0, "\"formats\":\"en-GB\",\"language\":\"en\"", "");
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &body);
    let mut expected = first_record("2026-12-14");
    expected.preferences.formats = Language::parse("en-GB");
    expected.preferences.language = Some(PersonPreferencesLanguage::En);
    assert_eq!(reply_of(&routes, patch).await, record_reply(&expected, 1));
}

#[tokio::test]
async fn con_19_6_test_case_7_the_system_motion_setting_is_never_overridden_toward_more_motion() {
    refused(&[(
        change_body(0, "\"reduced_motion\":\"off\"", ""),
        failure(ErrorCode::PERSON_PREFERENCE_INVALID),
    )])
    .await;
}

#[tokio::test]
async fn con_46_3_test_case_24_test_case_27_a_preference_equal_to_its_default_is_not_stored() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    let body = change_body(
        0,
        "\"theme\":\"system\",\"high_contrast\":\"system\",\"reduced_motion\":\"system\",\
         \"patterns\":false,\"shortcuts\":{\"single_key\":true,\"map\":{}},\"navigation\":{},\
         \"language\":\"es\",\"side_bar\":{\"collapsed\":false,\"dashboards\":{}},\
         \"editor\":{}",
        "",
    );
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &body);
    let mut expected = first_record("2026-12-14");
    expected.preferences.language = Some(PersonPreferencesLanguage::Es);
    assert_eq!(reply_of(&routes, patch).await, record_reply(&expected, 1));
    let body = change_body(
        1,
        "\"side_bar\":{\"collapsed\":false,\"width\":320,\"dashboards\":{\"d_one\":{}}},\
         \"editor\":{\"left_width\":280}",
        "",
    );
    let patch = request("PATCH", "/api/v1/me", Some(&session.cookie), &body);
    let (stored, state) = {
        let reply = reply_of(&routes, patch).await;
        let stored = server.stored().await;
        assert_eq!(reply, record_reply(stored.0.as_ref().unwrap(), 2));
        stored
    };
    let preferences = stored.unwrap().preferences;
    assert_eq!(state, 2);
    let side_bar = preferences.side_bar.unwrap();
    assert_eq!(
        (
            side_bar.collapsed,
            side_bar.dashboards,
            side_bar.width.map(SafeInteger::get)
        ),
        (None, None, Some(320))
    );
    assert_eq!(
        preferences.editor.unwrap().left_width.map(SafeInteger::get),
        Some(280)
    );
    assert_eq!(preferences.language, None);
}

#[tokio::test]
async fn con_46_4_test_case_25_two_windows_change_on_the_same_state() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    let first = change_body(0, "\"theme\":\"dark\"", "");
    let second = change_body(0, "\"theme\":\"light\"", "");
    let mut expected = first_record("2026-12-14");
    expected.preferences.theme = Some(PersonPreferencesTheme::Dark);
    let patch = |body: &str| request("PATCH", "/api/v1/me", Some(&session.cookie), body);
    assert_eq!(
        reply_of(&routes, patch(&first)).await,
        record_reply(&expected, 1)
    );
    assert_eq!(
        reply_of(&routes, patch(&second)).await,
        failure(ErrorCode::PERSON_STATE_CHANGED)
    );
    let ahead = change_body(5, "\"theme\":\"light\"", "");
    assert_eq!(
        reply_of(&routes, patch(&ahead)).await,
        failure(ErrorCode::PERSON_STATE_CHANGED)
    );
    assert_eq!(server.stored().await, (Some(expected), 1));
}

#[tokio::test]
async fn con_19_9_test_case_11_two_windows_change_two_preferences_and_both_end_applied() {
    let server = Server::new();
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let session = server.open(Opening::computer(0x31)).await;
    let patch = |body: &str| request("PATCH", "/api/v1/me", Some(&session.cookie), body);
    let first = change_body(0, "\"theme\":\"dark\"", "");
    reply_of(&routes, patch(&first)).await;
    let refused = reply_of(&routes, patch(&change_body(0, "\"patterns\":true", ""))).await;
    assert_eq!(refused, failure(ErrorCode::PERSON_STATE_CHANGED));
    let read = request("GET", "/api/v1/me", Some(&session.cookie), "");
    let mut expected = first_record("2026-12-14");
    expected.preferences.theme = Some(PersonPreferencesTheme::Dark);
    assert_eq!(reply_of(&routes, read).await, record_reply(&expected, 1));
    let again = change_body(1, "\"theme\":\"dark\",\"patterns\":true", "");
    expected.preferences.patterns = Some(true);
    assert_eq!(
        reply_of(&routes, patch(&again)).await,
        record_reply(&expected, 2)
    );
}
