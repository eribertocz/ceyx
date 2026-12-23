//! The answer at the return address (SGN-3.2 to SGN-3.5): test cases 2, 5 and 49.

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_client::Method;
use ceyx_http_server::{CookieValue, SetCookie};

use super::{ISSUER, OTHER_KEY, Setup, TOKEN, address, keys, parameter, parameters, query_of};
use crate::attempt::values::challenge_of;
use crate::attempt::{
    AcceptedAttempt, AttemptRefusal, FinishFailure, KeptPlace, ProviderAnswer, ResourceIndicator,
    SecretText, StartedAttempt, TokenAnswer,
};

/// A token answer of the provider.
const TOKENS: &str = r#"{"id_token":"header.claims.signature","access_token":"access","token_type":"Bearer","refresh_token":"refresh","expires_in":300}"#;

/// The `state` of the started attempt `started`.
fn state_of(started: &StartedAttempt) -> SecretText {
    let query = query_of(started.address.as_str());
    SecretText::new(parameter(&query, "state").unwrap().to_owned())
}

/// The cookie the browser that started `started` sends.
fn cookie_of(started: &StartedAttempt) -> CookieValue {
    let SetCookie::Set(_, value) = &started.cookie else {
        panic!("no cookie");
    };
    value.clone()
}

/// The answer of the provider to `started` with the code `code`.
fn answer_to(started: &StartedAttempt) -> ProviderAnswer {
    ProviderAnswer {
        state: Some(state_of(started)),
        code: Some(SecretText::new("code-1".to_owned())),
        iss: Some(ISSUER.to_owned()),
        error: None,
    }
}

/// Finishes `answer` in the browser that sends `cookie`, the provider answering `TOKENS`.
async fn finish(
    setup: &Setup,
    answer: &ProviderAnswer,
    cookie: Option<&CookieValue>,
) -> Result<AcceptedAttempt, FinishFailure> {
    setup.provider.answer(TOKEN, 200, TOKENS);
    setup.attempts().finish(answer, cookie).await
}

/// The reason `outcome` was refused, and its code `CYX_SIGN_FAILED`.
fn refusal(outcome: Result<AcceptedAttempt, FinishFailure>) -> AttemptRefusal {
    let failure = outcome.unwrap_err();
    assert_eq!(failure.failure().code_text(), "CYX_SIGN_FAILED");
    let FinishFailure::Refused(reason) = failure else {
        panic!("not refused");
    };
    reason
}

#[tokio::test]
async fn sgn_3_5_an_answer_is_accepted_once_and_its_code_exchanged() {
    let mut setup = Setup::new("");
    setup.settings.resource = ResourceIndicator::new("https://accipiter.example.com");
    let started = setup.start("/dashboards/sales").await;
    let accepted = finish(&setup, &answer_to(&started), Some(&cookie_of(&started)))
        .await
        .unwrap();
    assert_eq!(accepted.tokens.id_token.expose(), "header.claims.signature");
    assert_eq!(accepted.tokens.access_token.expose(), "access");
    assert_eq!(
        accepted.tokens.refresh_token.as_ref().unwrap().expose(),
        "refresh"
    );
    assert_eq!(accepted.tokens.expires_in, Some(300));
    let start_query = query_of(started.address.as_str());
    assert_eq!(
        Some(accepted.nonce.expose()),
        parameter(&start_query, "nonce")
    );
    let request = &setup.provider.requests()[0];
    assert_eq!(
        (request.method, request.address.as_str()),
        (Method::Post, TOKEN)
    );
    let form = parameters(std::str::from_utf8(&request.body).unwrap());
    assert_eq!(parameter(&form, "grant_type"), Some("authorization_code"));
    assert_eq!(parameter(&form, "code"), Some("code-1"));
    assert_eq!(parameter(&form, "resource"), None);
    let verifier = SecretText::new(parameter(&form, "code_verifier").unwrap().to_owned());
    assert_eq!(
        Some(challenge_of(&verifier).as_str()),
        parameter(&start_query, "code_challenge")
    );
    assert!(!format!("{accepted:?}").contains("access"));
}

#[tokio::test]
async fn sgn_3_5_test_case_2_an_answer_with_a_state_already_used_is_refused() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let cookie = cookie_of(&started);
    assert!(
        finish(&setup, &answer_to(&started), Some(&cookie))
            .await
            .is_ok()
    );
    let again = finish(&setup, &answer_to(&started), Some(&cookie)).await;
    assert_eq!(refusal(again), AttemptRefusal::StateUsed);
}

#[tokio::test]
async fn sgn_3_5_an_unknown_or_absent_state_is_refused() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let mut answer = answer_to(&started);
    answer.state = Some(SecretText::new("another-state".to_owned()));
    let unknown = finish(&setup, &answer, Some(&cookie_of(&started))).await;
    assert_eq!(refusal(unknown), AttemptRefusal::StateUnknown);
    answer.state = None;
    let absent = finish(&setup, &answer, Some(&cookie_of(&started))).await;
    assert_eq!(refusal(absent), AttemptRefusal::StateUnknown);
}

#[tokio::test]
async fn sgn_3_2_an_attempt_expires_after_its_life() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    setup.wait(600);
    let expired = finish(&setup, &answer_to(&started), Some(&cookie_of(&started))).await;
    assert_eq!(refusal(expired), AttemptRefusal::StateExpired);
}

#[tokio::test]
async fn sgn_3_2_an_attempt_is_usable_until_its_life_ends() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    setup.wait(599);
    assert!(
        finish(&setup, &answer_to(&started), Some(&cookie_of(&started)))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn sgn_3_5_an_absent_or_different_cookie_is_refused_and_uses_the_attempt() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let absent = finish(&setup, &answer_to(&started), None).await;
    assert_eq!(refusal(absent), AttemptRefusal::CookieAbsent);
    let other = setup.start("/").await;
    let different = finish(&setup, &answer_to(&other), Some(&cookie_of(&started))).await;
    assert_eq!(refusal(different), AttemptRefusal::CookieDifferent);
    let after = finish(&setup, &answer_to(&started), Some(&cookie_of(&started))).await;
    assert_eq!(refusal(after), AttemptRefusal::StateUsed);
}

#[tokio::test]
async fn sgn_3_5_an_answer_with_an_error_or_without_a_code_is_refused() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let mut answer = answer_to(&started);
    answer.error = Some("access_denied".to_owned());
    let error = finish(&setup, &answer, Some(&cookie_of(&started))).await;
    assert_eq!(refusal(error), AttemptRefusal::ProviderError);
    let started = setup.start("/").await;
    let mut answer = answer_to(&started);
    answer.code = None;
    let no_code = finish(&setup, &answer, Some(&cookie_of(&started))).await;
    assert_eq!(refusal(no_code), AttemptRefusal::CodeAbsent);
}

#[tokio::test]
async fn sgn_3_5_a_code_that_cannot_be_exchanged_is_refused() {
    let answers = [
        (400, r#"{"error":"invalid_grant"}"#),
        (200, r#"{"access_token":"a","token_type":"Bearer"}"#),
        (
            200,
            r#"{"id_token":"i","access_token":"a","token_type":"MAC"}"#,
        ),
        (302, ""),
        (
            200,
            r#"{"id_token":"i","access_token":"a","token_type":"Bearer","refresh_token":5}"#,
        ),
        (
            200,
            r#"{"id_token":"i","access_token":"a","token_type":"Bearer","expires_in":"300"}"#,
        ),
        (200, r#"{"id_token":"i","token_type":"Bearer"}"#),
        (
            200,
            r#"{"id_token":"i","access_token":"","token_type":"Bearer"}"#,
        ),
        (
            200,
            r#"{"id_token":"","access_token":"a","token_type":"Bearer"}"#,
        ),
        (
            200,
            r#"{"id_token":7,"access_token":"a","token_type":"Bearer"}"#,
        ),
    ];
    for (status, body) in answers {
        let setup = Setup::new("");
        let started = setup.start("/").await;
        setup.provider.answer(TOKEN, status, body);
        let outcome = setup
            .attempts()
            .finish(&answer_to(&started), Some(&cookie_of(&started)))
            .await;
        assert_eq!(refusal(outcome), AttemptRefusal::ExchangeFailed, "{body}");
    }
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let unreachable = setup
        .attempts()
        .finish(&answer_to(&started), Some(&cookie_of(&started)))
        .await;
    assert_eq!(refusal(unreachable), AttemptRefusal::ExchangeFailed);
}

#[tokio::test]
async fn sgn_3_4_an_iss_other_than_the_issuer_is_refused() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let mut answer = answer_to(&started);
    answer.iss = Some(format!("{ISSUER}/"));
    let other = finish(&setup, &answer, Some(&cookie_of(&started))).await;
    assert_eq!(refusal(other), AttemptRefusal::IssuerDifferent);
    let started = setup.start("/").await;
    let mut answer = answer_to(&started);
    answer.iss = None;
    assert!(
        finish(&setup, &answer, Some(&cookie_of(&started)))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn sgn_3_4_test_case_54_an_answer_without_the_iss_the_provider_promises_is_refused() {
    let setup = Setup::new(r#","authorization_response_iss_parameter_supported":true"#);
    let started = setup.start("/").await;
    let mut answer = answer_to(&started);
    answer.iss = None;
    let absent = finish(&setup, &answer, Some(&cookie_of(&started))).await;
    assert_eq!(refusal(absent), AttemptRefusal::IssuerAbsent);
    let started = setup.start("/").await;
    assert!(
        finish(&setup, &answer_to(&started), Some(&cookie_of(&started)))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn sgn_3_3_test_case_5_the_person_lands_on_the_kept_place_and_the_return_address_is_fixed() {
    let setup = Setup::new("");
    let started = setup.start("/dashboards/sales?tab=2").await;
    let accepted = finish(&setup, &answer_to(&started), Some(&cookie_of(&started)))
        .await
        .unwrap();
    assert_eq!(accepted.place.as_str(), "/dashboards/sales?tab=2");
    let form = parameters(std::str::from_utf8(&setup.provider.requests()[0].body).unwrap());
    assert_eq!(
        parameter(&form, "redirect_uri"),
        Some("https://ceyx.example.test/signin/return")
    );
}

#[tokio::test]
async fn sgn_3_2_test_case_49_an_attempt_whose_step_does_not_open_is_refused() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let other_keys = keys(OTHER_KEY);
    setup.provider.answer(TOKEN, 200, TOKENS);
    let outcome = setup
        .attempts_with(&other_keys)
        .finish(&answer_to(&started), Some(&cookie_of(&started)))
        .await;
    assert_eq!(refusal(outcome), AttemptRefusal::NotOpened);
    assert!(setup.provider.requests().is_empty());
}

#[tokio::test]
async fn sgn_3_2_an_attempt_another_server_used_first_is_refused_as_used() {
    let other = Setup::new("");
    let other_keys = keys(OTHER_KEY);
    let attempts = other.attempts_with(&other_keys);
    let started = attempts
        .start(address(1), KeptPlace::new("/").unwrap())
        .await
        .unwrap();
    other.provider.answer(TOKEN, 200, TOKENS);
    let used = attempts
        .finish(&answer_to(&started), Some(&cookie_of(&started)))
        .await;
    assert!(used.is_ok());
    let setup = Setup::new("");
    let started = setup.start("/").await;
    setup.store.taken_first(other.store.objects());
    let outcome = finish(&setup, &answer_to(&started), Some(&cookie_of(&started))).await;
    assert_eq!(refusal(outcome), AttemptRefusal::StateUsed);
}

#[tokio::test]
async fn sgn_3_5_a_failure_of_storage_is_answered_unchanged() {
    let corrupt = Failure::new(ErrorCode::STO_CORRUPT);
    for fail_reads in [true, false] {
        let setup = Setup::new("");
        let started = setup.start("/").await;
        if fail_reads {
            setup.store.fail_reads();
        } else {
            setup.store.fail_creates();
        }
        let outcome = finish(&setup, &answer_to(&started), Some(&cookie_of(&started))).await;
        let failure = outcome.unwrap_err();
        assert_eq!(failure, FinishFailure::Failed(corrupt));
        assert_eq!(failure.failure(), corrupt);
    }
}

#[tokio::test]
async fn sgn_1_3_the_answer_of_the_provider_shows_no_state_and_no_code_when_printed() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let answer = answer_to(&started);
    let printed = format!("{answer:?}");
    assert!(!printed.contains("code-1"), "{printed}");
    assert!(!printed.contains(state_of(&started).expose()), "{printed}");
    assert!(printed.contains(ISSUER), "{printed}");
}

#[test]
fn sgn_1_3_a_token_answer_shows_no_token_when_printed() {
    let answer = TokenAnswer {
        id_token: Some(SecretText::new("identity-token".to_owned())),
        access_token: SecretText::new("access-token".to_owned()),
        refresh_token: Some(SecretText::new("refresh-token".to_owned())),
        expires_in: Some(300),
    };
    assert_eq!(format!("{answer:?}"), "TokenAnswer(..)");
}

#[test]
fn sgn_3_5_every_reason_has_a_name_for_the_log() {
    let reasons = [
        AttemptRefusal::StateUnknown,
        AttemptRefusal::StateUsed,
        AttemptRefusal::StateExpired,
        AttemptRefusal::NotOpened,
        AttemptRefusal::ReturnAddressDifferent,
        AttemptRefusal::CookieAbsent,
        AttemptRefusal::CookieDifferent,
        AttemptRefusal::IssuerDifferent,
        AttemptRefusal::IssuerAbsent,
        AttemptRefusal::ProviderError,
        AttemptRefusal::CodeAbsent,
        AttemptRefusal::ExchangeFailed,
    ];
    let mut names: Vec<&str> = reasons.iter().map(|reason| reason.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), reasons.len());
}
