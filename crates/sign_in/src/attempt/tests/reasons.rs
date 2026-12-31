//! Why a sign-in was refused, as the log may say it (SGN-12): the names, the levels, and of what the
//! provider answered only the status and a code of the standards.

use ceyx_http_client::OutboundFailure;

use super::fakes::FakeProvider;
use super::user_information::FailingProvider;
use super::{ISSUER, KEYS_ADDRESS, PUSHED, Setup, TOKEN, metadata, parameter, query_of};
use crate::attempt::{
    AccipiterScope, AttemptRefusal, GroupsSource, ProviderAnswer, ProviderKeys, ProviderSaid,
    RefusalReason, SecretText, SignInRefusal, StartFailure, discover_or_say_why,
};

/// The address of the discovery document of the issuer.
const DISCOVERY: &str = "https://id.example.test/realms/ceyx/.well-known/openid-configuration";

/// A text no line may hold: a token, a line break and markup.
const HOSTILE: &str = r"<b>secret-token</b>\n{}";

/// The name, whether it is a warning, the status and the code of `refusal`.
type Told = (&'static str, bool, Option<u16>, Option<&'static str>);

/// What `refusal` tells the log.
fn told(refusal: SignInRefusal) -> Told {
    let said = refusal.said();
    (
        refusal.name(),
        refusal.is_warning(),
        said.status(),
        said.code(),
    )
}

/// What a start tells the log, its pushed request ending as `prepare` says.
async fn told_by_pushed(prepare: impl Fn(&FakeProvider)) -> Told {
    let setup = Setup::new(&format!(
        r#","pushed_authorization_request_endpoint":"{PUSHED}""#
    ));
    prepare(&setup.provider);
    match setup.start_from(&setup.attempts(), 1, "/").await {
        Err(StartFailure::Refused(refusal)) => told(refusal),
        other => panic!("{other:?}"),
    }
}

/// An accepted answer to a new attempt of `setup` with `error`, exchanged at a provider that
/// answers `status` and `body`: what it tells the log, or the scopes that were not given.
async fn returned(
    error: Option<&str>,
    status: u16,
    body: &str,
) -> Result<Vec<AccipiterScope>, Told> {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let query = query_of(started.address.as_str());
    let answer = ProviderAnswer {
        state: parameter(&query, "state").map(|state| SecretText::new(state.to_owned())),
        code: Some(SecretText::new("code-1".to_owned())),
        iss: None,
        error: error.map(str::to_owned),
    };
    setup.provider.answer(TOKEN, status, body);
    let ceyx_http_server::SetCookie::Set(_, cookie) = &started.cookie else {
        panic!("no cookie");
    };
    let accepted = setup.accept(&answer, Some(cookie)).await.unwrap();
    match setup.attempts().exchange_code(accepted).await {
        Ok(attempt) => Ok(attempt.missing_scopes),
        Err(refused) => Err(told(refused.refusal())),
    }
}

#[tokio::test]
async fn sgn_12_2_test_case_2_a_discovery_that_fails_says_the_status_of_its_answer() {
    let hostile = format!(r#"{{"error":"{HOSTILE}"}}"#);
    let answers = [
        (500, "", (Some(500), None)),
        (302, "", (Some(302), None)),
        (200, "<!doctype html><title>x</title>", (Some(200), None)),
        (200, "{}", (Some(200), None)),
        (503, r#"{"error":7}"#, (Some(503), Some("unrecognized"))),
        (400, hostile.as_str(), (Some(400), Some("unrecognized"))),
    ];
    for (status, body, (said, code)) in answers {
        let provider = FakeProvider::default();
        provider.answer(DISCOVERY, status, body);
        let unread = discover_or_say_why(&provider, ISSUER, GroupsSource::IdToken)
            .await
            .unwrap_err();
        assert_eq!(
            told(unread.refusal()),
            ("discovery_failed", true, said, code)
        );
        let failure = unread.failure();
        assert_eq!(failure.code_text(), "CYX_SIGN_PROVIDER_UNAVAILABLE");
    }
    let unreachable = FakeProvider::default();
    let unread = discover_or_say_why(&unreachable, ISSUER, GroupsSource::IdToken)
        .await
        .unwrap_err();
    assert_eq!(
        told(unread.refusal()),
        ("discovery_failed", true, None, None)
    );
}

#[tokio::test]
async fn sgn_12_2_keys_that_cannot_be_read_are_keys_failed() {
    let clock = ceyx_clock_and_randomness::ManualClock::new(
        ceyx_clock_and_randomness::WallTime::from_unix_nanoseconds(super::START_NANOSECONDS),
    );
    for (answer, said) in [
        (Some((404, "")), Some(404)),
        (Some((200, "{}")), Some(200)),
        (None, None),
    ] {
        let provider = FakeProvider::default();
        if let Some((status, body)) = answer {
            provider.answer(KEYS_ADDRESS, status, body);
        }
        let Err(unread) = ProviderKeys::read(&provider, &metadata(""), &clock).await else {
            panic!("keys read");
        };
        assert_eq!(told(unread.refusal()), ("keys_failed", true, said, None));
    }
}

#[tokio::test]
async fn sgn_12_2_a_call_that_could_not_be_made_has_no_answer_and_its_failure_is_unchanged() {
    let internal = ceyx_contracts::error::Failure::internal();
    let discovery = discover_or_say_why(&FailingProvider, ISSUER, GroupsSource::IdToken).await;
    let clock = ceyx_clock_and_randomness::ManualClock::new(
        ceyx_clock_and_randomness::WallTime::from_unix_nanoseconds(super::START_NANOSECONDS),
    );
    let keys = ProviderKeys::read(&FailingProvider, &metadata(""), &clock).await;
    for (unread, name) in [
        (discovery.err(), "discovery_failed"),
        (keys.err(), "keys_failed"),
    ] {
        let unread = unread.unwrap();
        assert_eq!(told(unread.refusal()), (name, true, None, None));
        assert_eq!(unread.failure(), internal);
    }
}

#[tokio::test]
async fn sgn_12_2_sgn_12_3_test_case_3_a_pushed_request_is_refused_or_failed() {
    let refused = "pushed_request_refused";
    let failed = "pushed_request_failed";
    let client = r#"{"error":"invalid_client","error_description":"secret-token"}"#;
    for (status, body, name, code) in [
        (401, client, refused, Some("invalid_client")),
        (500, "", refused, None),
        (302, "", refused, None),
        (201, "{}", failed, None),
        (200, "not json", failed, None),
    ] {
        let line = told_by_pushed(|provider| provider.answer(PUSHED, status, body)).await;
        assert_eq!(line, (name, true, Some(status), code), "{status} {body}");
    }
    let line = told_by_pushed(|provider| provider.fail(PUSHED, OutboundFailure::TimedOut)).await;
    assert_eq!(line, (failed, true, None, None));
}

#[tokio::test]
async fn sgn_12_3_test_case_3_a_code_not_exchanged_says_the_status_and_the_code() {
    let client = r#"{"error":"invalid_client"}"#;
    let line = returned(None, 401, client).await.unwrap_err();
    let code = Some("invalid_client");
    assert_eq!(line, ("exchange_failed", true, Some(401), code));
    let line = returned(None, 200, "{}").await.unwrap_err();
    assert_eq!(line, ("exchange_failed", true, Some(200), None));
}

#[tokio::test]
async fn sgn_12_3_sgn_12_4_test_case_4_the_error_of_the_return_is_a_code_of_the_standards() {
    for (error, is_warning, code) in [
        ("invalid_scope", true, "invalid_scope"),
        ("access_denied", false, "access_denied"),
        ("login_required", false, "login_required"),
        ("Access_denied", true, "unrecognized"),
        ("access_denied ", true, "unrecognized"),
        ("", true, "unrecognized"),
        (HOSTILE, true, "unrecognized"),
    ] {
        let line = returned(Some(error), 200, "{}").await.unwrap_err();
        assert_eq!(line, ("provider_error", is_warning, None, Some(code)));
    }
}

#[test]
fn sgn_12_4_every_code_of_the_rule_is_written_as_it_is() {
    let rule = include_str!("../../../../../spec/behavior/sign-in-reasons.md");
    let start = rule.find("none when there was no `error`: ").unwrap();
    let list = &rule[start..start + rule[start..].find("(OpenID Connect Core").unwrap()];
    let codes: Vec<&str> = list.split('`').skip(3).step_by(2).collect();
    assert_eq!(codes.len(), 20);
    for code in codes {
        assert_eq!(ProviderSaid::in_parameter(code).code(), Some(code));
    }
}

#[test]
fn sgn_12_1_a_check_of_ceyx_is_told_as_information_by_its_name() {
    let nothing = ProviderSaid::default();
    let refusal = AttemptRefusal::StateUnknown.having_said(nothing);
    assert_eq!(told(refusal), ("state_unknown", false, None, None));
    let no_role = SignInRefusal::explained(RefusalReason::NoRole, nothing);
    assert_eq!(told(no_role), ("no_role", false, None, None));
    let no_groups = SignInRefusal::explained(RefusalReason::NoGroups, nothing);
    assert_eq!(told(no_groups), ("no_groups", true, None, None));
}

#[test]
fn sgn_12_4_an_answer_shows_no_error_of_the_provider_when_printed() {
    let answer = ProviderAnswer {
        error: Some(HOSTILE.to_owned()),
        ..ProviderAnswer::default()
    };
    let printed = format!("{answer:?}");
    assert!(!printed.contains("secret-token"), "{printed}");
}

/// A token answer of status 200 with `scope` as its member `scope`, written as JSON.
fn tokens(scope: Option<&str>) -> String {
    let scope = scope.map_or_else(String::new, |scope| format!(r#","scope":{scope}"#));
    format!(r#"{{"id_token":"i","access_token":"a","token_type":"Bearer"{scope}}}"#)
}

#[tokio::test]
async fn sgn_12_5_test_case_6_the_scopes_asked_for_and_not_given_are_told() {
    use AccipiterScope::{Discover, Query};
    for (scope, missing) in [
        (Some(r#""openid accipiter:discover""#), vec![Query]),
        (Some(r#""openid""#), vec![Discover, Query]),
        (Some(r#""""#), vec![Discover, Query]),
        (
            Some(r#""accipiter:discovery Accipiter:query""#),
            vec![Discover, Query],
        ),
        (
            Some(r#""accipiter:query openid accipiter:discover""#),
            vec![],
        ),
        (Some("7"), vec![]),
        (None, vec![]),
    ] {
        let given = returned(None, 200, &tokens(scope)).await;
        assert_eq!(given, Ok(missing), "{scope:?}");
    }
}

#[test]
fn sgn_12_5_each_scope_of_accipiter_has_its_line() {
    let lines = AccipiterScope::IN_ORDER.map(AccipiterScope::missing_line);
    let expected = ["discover", "query", "background"]
        .map(|scope| format!("sign_in_scope_missing.accipiter_{scope}"));
    assert_eq!(lines.map(str::to_owned), expected);
}
