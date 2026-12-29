//! The groups read from the user information endpoint at sign-in (SGN-2.2, SGN-3.21).

use ceyx_contracts::error::Failure;
use ceyx_http_client::{Method, OutboundFailure};

use super::fakes::FakeProvider;
use super::{ISSUER, discovery_document};
use crate::attempt::{
    GroupsSource, ProviderCalls, ProviderFuture, ProviderMetadata, ProviderRequest,
    RefusedUserInformation, SecretText, UserInformationRefusal, discover, read_user_information,
};

/// The address of the discovery document of the issuer.
const DISCOVERY: &str = "https://id.example.test/realms/ceyx/.well-known/openid-configuration";

/// The user information endpoint of the issuer.
const USER_INFORMATION: &str =
    "https://id.example.test/realms/ceyx/protocol/openid-connect/userinfo";

/// The `sub` of the ID token.
const SUBJECT: &str = "person-7";

/// The invented access token.
const ACCESS_TOKEN: &str = "access-token-of-the-person";

/// The member that names the user information endpoint.
fn endpoint_member(address: &str) -> String {
    format!(r#","userinfo_endpoint":"{address}""#)
}

/// The metadata of a provider whose groups are read from its user information endpoint.
fn metadata() -> ProviderMetadata {
    let document = discovery_document(&endpoint_member(USER_INFORMATION));
    ProviderMetadata::read(document.as_bytes(), ISSUER, GroupsSource::UserInformation).unwrap()
}

/// What reading the user information gives when the endpoint answers `status` and `body`.
async fn read_answer(
    status: u16,
    body: &str,
) -> Result<crate::attempt::UserInformation, RefusedUserInformation> {
    let provider = FakeProvider::default();
    provider.answer(USER_INFORMATION, status, body);
    read(&provider).await
}

/// The user information read from `calls` for the person `person-7`.
async fn read(
    calls: &dyn ProviderCalls,
) -> Result<crate::attempt::UserInformation, RefusedUserInformation> {
    read_user_information(
        calls,
        &metadata(),
        &SecretText::new(ACCESS_TOKEN.to_owned()),
        SUBJECT,
    )
    .await
}

/// A provider whose every call fails for the caller.
pub(super) struct FailingProvider;

impl ProviderCalls for FailingProvider {
    fn call(&self, _request: ProviderRequest) -> ProviderFuture<'_> {
        Box::pin(async { Err(Failure::internal()) })
    }
}

#[test]
fn sgn_2_2_sgn_3_21_the_user_information_endpoint_is_required_only_for_its_groups() {
    let without = discovery_document("");
    let plain = discovery_document(&endpoint_member("http://id.example.test/userinfo"));
    let with = discovery_document(&endpoint_member(USER_INFORMATION));
    let read = |document: &str, source| ProviderMetadata::read(document.as_bytes(), ISSUER, source);
    assert!(read(&without, GroupsSource::UserInformation).is_none());
    assert!(read(&plain, GroupsSource::UserInformation).is_none());
    let found = read(&with, GroupsSource::UserInformation).unwrap();
    assert_eq!(found.user_information_endpoint(), Some(USER_INFORMATION));
    assert!(read(&without, GroupsSource::IdToken).is_some());
    assert!(read(&plain, GroupsSource::IdToken).is_some());
}

#[tokio::test]
async fn sgn_3_21_test_case_61_no_user_information_endpoint_is_a_failure_of_the_provider() {
    let provider = FakeProvider::default();
    provider.answer(DISCOVERY, 200, &discovery_document(""));
    let failure = discover(&provider, ISSUER, GroupsSource::UserInformation)
        .await
        .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_SIGN_PROVIDER_UNAVAILABLE");
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 30);
}

#[tokio::test]
async fn sgn_3_21_the_endpoint_is_asked_once_with_the_access_token() {
    let provider = FakeProvider::default();
    provider.answer(
        USER_INFORMATION,
        200,
        r#"{"sub":"person-7","groups":["sales","finance"]}"#,
    );
    let information = read(&provider).await.unwrap();
    let groups: Vec<String> = information
        .groups("groups")
        .iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(groups, ["sales", "finance"]);
    let requests = provider.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Get);
    assert_eq!(requests[0].address, USER_INFORMATION);
    assert!(requests[0].body.is_empty());
    let authorization = requests[0]
        .headers
        .iter()
        .find(|(name, _)| name == "Authorization")
        .map(|(_, value)| value.clone());
    assert_eq!(
        authorization,
        Some(format!("Bearer {ACCESS_TOKEN}").into_bytes())
    );
}

#[tokio::test]
async fn sgn_3_21_the_configured_claim_is_read_and_a_missing_one_gives_no_groups() {
    let body = r#"{"sub":"person-7","roles":["sales"],"groups":"sales"}"#;
    let information = read_answer(200, body).await.unwrap();
    assert_eq!(information.groups("roles").iter().count(), 1);
    assert!(information.groups("groups").is_empty());
    assert!(information.groups("teams").is_empty());
    assert!(information.states_groups("roles"));
    assert!(!information.states_groups("teams"));
}

#[tokio::test]
async fn sgn_3_21_sgn_12_1_a_provider_without_the_endpoint_is_not_asked() {
    let provider = FakeProvider::default();
    let metadata = super::metadata("");
    let token = SecretText::new(ACCESS_TOKEN.to_owned());
    let refused = read_user_information(&provider, &metadata, &token, SUBJECT)
        .await
        .unwrap_err();
    assert_eq!(refused.reason, UserInformationRefusal::CallFailed);
    assert_eq!(refused.said.status(), None);
    assert!(provider.requests().is_empty());
}

#[tokio::test]
async fn sgn_12_1_a_refused_user_information_says_the_status_of_its_answer() {
    let refused = read_answer(403, r#"{"error":"insufficient_scope"}"#).await;
    let refusal = refused.unwrap_err().refusal();
    assert_eq!(refusal.name(), "user_information_call_failed");
    assert!(!refusal.is_warning());
    assert_eq!(refusal.said().status(), Some(403));
    assert_eq!(refusal.said().code(), Some("unrecognized"));
}

#[tokio::test]
async fn sgn_3_21_test_case_61_a_call_that_fails_is_refused() {
    let body = r#"{"sub":"person-7","groups":["sales"]}"#;
    for status in [302, 401, 500] {
        let refusal = read_answer(status, body).await.unwrap_err();
        assert_eq!(
            refusal.reason,
            UserInformationRefusal::CallFailed,
            "{status}"
        );
    }
    for failure in [
        OutboundFailure::Unreachable,
        OutboundFailure::AnswerTooLarge,
    ] {
        let provider = FakeProvider::default();
        provider.fail(USER_INFORMATION, failure);
        let refusal = read(&provider).await.unwrap_err();
        assert_eq!(refusal.reason, UserInformationRefusal::CallFailed);
    }
    let refusal = read(&FailingProvider).await.unwrap_err();
    assert_eq!(refusal.reason, UserInformationRefusal::CallFailed);
    assert_eq!(refusal.reason.failure().code_text(), "CYX_SIGN_FAILED");
}

#[tokio::test]
async fn sgn_3_21_an_answer_that_is_not_one_json_object_is_refused() {
    for body in [
        "[]",
        "not json",
        "eyJhbGciOiJSUzI1NiJ9.e30.c2ln",
        r#"{"sub":"a","sub":"a"}"#,
    ] {
        let refusal = read_answer(200, body).await.unwrap_err();
        assert_eq!(
            refusal.reason,
            UserInformationRefusal::NotAnObject,
            "{body}"
        );
        assert_eq!(refusal.reason.failure().code_text(), "CYX_SIGN_FAILED");
    }
}

#[tokio::test]
async fn sgn_3_21_test_case_61_a_sub_that_differs_is_refused() {
    for body in [
        r#"{"sub":"person-8","groups":["sales"]}"#,
        r#"{"sub":"Person-7","groups":["sales"]}"#,
        r#"{"groups":["sales"]}"#,
        r#"{"sub":7,"groups":["sales"]}"#,
    ] {
        let refusal = read_answer(200, body).await.unwrap_err();
        assert_eq!(
            refusal.reason,
            UserInformationRefusal::SubjectDifferent,
            "{body}"
        );
        assert_eq!(refusal.reason.failure().code_text(), "CYX_SIGN_FAILED");
    }
}

#[tokio::test]
async fn sgn_1_3_the_user_information_shows_nothing_when_printed() {
    let body = r#"{"sub":"person-7","email":"someone@example.test","groups":["sales"]}"#;
    let information = read_answer(200, body).await.unwrap();
    assert_eq!(format!("{information:?}"), "UserInformation(..)");
}

#[test]
fn sgn_3_21_every_refusal_of_the_user_information_has_a_name_for_the_log() {
    let names = [
        UserInformationRefusal::CallFailed,
        UserInformationRefusal::NotAnObject,
        UserInformationRefusal::SubjectDifferent,
    ]
    .map(UserInformationRefusal::as_str);
    assert_eq!(
        names,
        [
            "user_information_call_failed",
            "user_information_not_an_object",
            "user_information_subject_different",
        ]
    );
}
