//! The line of a refused sign-in, which tells whoever runs the server why (SGN-12), while the person
//! gets the answer they always got.

use std::time::Duration;

use ceyx_http_server::Reply;
use ceyx_sign_in::attempt::{GroupsSource, StartLimits};

use super::fakes::FakeProvider;
use super::refusal::events_of;
use super::{
    DISCOVERY, ID_TOKEN, ID_TOKEN_WITHOUT_ROLE, KEYS_ADDRESS, REQUEST_ID, STATE, Server,
    TOKEN_ENDPOINT, attempt_cleared, attempt_cookie, discovery_document, failure_page_of, get,
    key_set, token_answer, valid_return,
};

/// The pushed authorization request endpoint of the invented issuer.
const PUSHED: &str = "https://id.example.com/par";

/// Its user information endpoint.
const USER_INFORMATION: &str = "https://id.example.com/userinfo";

/// The fields of one event.
type Line = Vec<(String, String)>;

/// The line `event` at `level` with `code`, and `answered`, the code and the status of the provider.
fn line(level: &str, event: &str, code: &str, answered: (Option<&str>, Option<u16>)) -> Line {
    let request_id = REQUEST_ID.to_string();
    let status = answered.1.map(|status| status.to_string());
    [
        ("level", Some(level)),
        ("event", Some(event)),
        ("code", Some(code)),
        ("request_id", Some(request_id.as_str())),
        ("neighbor_code", answered.0),
        ("neighbor_status", status.as_deref()),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name.to_owned(), value?.to_owned())))
    .collect()
}

/// The answer of `server` to `GET target` with the cookie of the first attempt, after `before`, and
/// the lines it wrote.
async fn answered(server: &Server, before: &[&str], target: &str) -> (Reply, Vec<Line>) {
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    for before in before {
        let _ = get(&routes, before, &[]).await;
    }
    let cookie = attempt_cookie();
    let mut reply = None;
    let lines = events_of(async {
        reply = Some(get(&routes, target, &[("Cookie", &cookie)]).await);
    })
    .await;
    (reply.unwrap(), lines)
}

/// The answer and the lines of the valid return of a sign-in started at `server`.
async fn returned(server: &Server) -> (Reply, Vec<Line>) {
    answered(server, &["/signin"], &valid_return()).await
}

/// The discovery document with the member `name` of value `address`.
fn discovery_with(name: &str, address: &str) -> String {
    let document = discovery_document();
    let open = document.strip_suffix('}').unwrap();
    format!(r#"{open},"{name}":"{address}"}}"#)
}

#[tokio::test]
async fn sgn_12_1_sgn_12_2_test_case_1_no_role_and_no_groups_differ_only_in_the_log() {
    let code = "CYX_SIGN_NO_ROLE";
    let expected = failure_page_of(code).with_cookie(attempt_cleared());
    for (id_token, claim, level, event) in [
        (ID_TOKEN_WITHOUT_ROLE, "groups", "INFO", "no_role"),
        (ID_TOKEN, "absent", "WARN", "no_groups"),
        // The claim `name` is a text.
        (ID_TOKEN, "name", "WARN", "no_groups"),
    ] {
        let mut server = Server::new(id_token);
        claim.clone_into(&mut server.entries[0].identity.groups_claim);
        let (reply, lines) = returned(&server).await;
        // The same bytes: the page does not tell which refusal it was.
        assert_eq!(reply, expected, "{claim}");
        let event = format!("sign_in_refused.{event}");
        assert_eq!(lines, [line(level, &event, code, (None, None))]);
    }
}

#[tokio::test]
async fn sgn_12_2_the_groups_of_the_user_information_are_told_apart_too() {
    for (groups, level, event) in [
        (r#"["visitors"]"#, "INFO", "no_role"),
        ("[]", "INFO", "no_role"),
        (r#""bi-authors""#, "WARN", "no_groups"),
        (r#"["bi-authors",1]"#, "WARN", "no_groups"),
    ] {
        let mut server = Server::new(ID_TOKEN);
        server.entries[0].identity.groups_from = GroupsSource::UserInformation;
        let document = discovery_with("userinfo_endpoint", USER_INFORMATION);
        server.provider.answer(DISCOVERY, 200, &document);
        let body = format!(r#"{{"sub":"person-0001","groups":{groups}}}"#);
        server.provider.answer(USER_INFORMATION, 200, &body);
        let (_, lines) = returned(&server).await;
        let event = format!("sign_in_refused.{event}");
        let expected = line(level, &event, "CYX_SIGN_NO_ROLE", (None, None));
        assert_eq!(lines, [expected], "{groups}");
    }
}

#[tokio::test]
async fn sgn_12_1_a_user_information_refused_says_the_status_of_the_provider() {
    for (status, body, name, code) in [
        (
            401,
            r#"{"error":"invalid_token"}"#,
            "call_failed",
            Some("unrecognized"),
        ),
        (200, "<b>", "not_an_object", None),
        (200, r#"{"sub":"other"}"#, "subject_different", None),
    ] {
        let mut server = Server::new(ID_TOKEN);
        server.entries[0].identity.groups_from = GroupsSource::UserInformation;
        let document = discovery_with("userinfo_endpoint", USER_INFORMATION);
        server.provider.answer(DISCOVERY, 200, &document);
        server.provider.answer(USER_INFORMATION, status, body);
        let (_, lines) = returned(&server).await;
        let event = format!("sign_in_refused.user_information_{name}");
        let expected = line("INFO", &event, "CYX_SIGN_FAILED", (code, Some(status)));
        assert_eq!(lines, [expected]);
    }
}

#[tokio::test]
async fn sgn_12_2_test_case_2_a_start_whose_provider_cannot_be_read_says_which_part_failed() {
    let code = "CYX_SIGN_PROVIDER_UNAVAILABLE";
    let html = "<!doctype html><title>Down</title>";
    let good = discovery_document();
    let discovery = "sign_in_refused.discovery_failed";
    let keys = "sign_in_refused.keys_failed";
    for (document, set, event, status) in [
        (None, None, discovery, None),
        (Some((500, "")), None, discovery, Some(500)),
        (Some((200, html)), None, discovery, Some(200)),
        (Some((200, good.as_str())), None, keys, None),
        (Some((200, good.as_str())), Some((404, "")), keys, Some(404)),
    ] {
        let provider = FakeProvider::default();
        for (address, answer) in [(DISCOVERY, document), (KEYS_ADDRESS, set)] {
            if let Some((status, body)) = answer {
                provider.answer(address, status, body);
            }
        }
        let server = Server::with_provider(provider, StartLimits::new(20, 10_000));
        let (reply, lines) = answered(&server, &[], "/signin").await;
        assert_eq!(reply, failure_page_of(code));
        assert_eq!(lines, [line("WARN", event, code, (None, status))]);
    }
}

#[tokio::test]
async fn sgn_12_3_test_case_3_a_wrong_client_secret_is_read_in_the_line() {
    let client = r#"{"error":"invalid_client"}"#;
    let answered_by = (Some("invalid_client"), Some(401));
    let server = Server::new(ID_TOKEN);
    let document = discovery_with("pushed_authorization_request_endpoint", PUSHED);
    server.provider.answer(DISCOVERY, 200, &document);
    server.provider.answer(PUSHED, 401, client);
    let (reply, lines) = answered(&server, &[], "/signin").await;
    let code = "CYX_SIGN_PROVIDER_UNAVAILABLE";
    assert_eq!(reply, failure_page_of(code));
    let event = "sign_in_refused.pushed_request_refused";
    assert_eq!(lines, [line("WARN", event, code, answered_by)]);
    let server = Server::new(ID_TOKEN);
    server.provider.answer(TOKEN_ENDPOINT, 401, client);
    let (_, lines) = returned(&server).await;
    let event = "sign_in_refused.exchange_failed";
    let expected = line("WARN", event, "CYX_SIGN_FAILED", answered_by);
    assert_eq!(lines, [expected]);
}

#[tokio::test]
async fn sgn_12_3_sgn_12_4_test_case_4_the_error_the_provider_sends_back_is_read_in_the_line() {
    for (error, level, code) in [
        ("invalid_scope", "WARN", "invalid_scope"),
        ("access_denied", "INFO", "access_denied"),
        (
            "%3Cb%3Ex%3C%2Fb%3E&error_description=invented%0Adescription",
            "WARN",
            "unrecognized",
        ),
    ] {
        let server = Server::new(ID_TOKEN);
        let target = format!("/signin/return?state={STATE}&error={error}");
        let (_, lines) = answered(&server, &["/signin"], &target).await;
        let event = "sign_in_refused.provider_error";
        let expected = line(level, event, "CYX_SIGN_FAILED", (Some(code), None));
        assert_eq!(lines, [expected]);
    }
}

#[tokio::test]
async fn sgn_12_1_test_case_5_a_start_over_the_limit_leaves_no_line() {
    let server = Server::new(ID_TOKEN);
    let (reply, lines) = answered(&server, &["/signin"; 20], "/signin").await;
    let page = format!("{reply:?}");
    assert!(!page.contains("ToIdentityProvider"), "{page}");
    assert_eq!(server.stored_attempts(), 20);
    assert_eq!(lines, Vec::<Line>::new());
}

#[tokio::test]
async fn sgn_12_1_sgn_3_19_a_flood_of_starts_with_the_provider_down_stays_under_the_limit() {
    let limits = StartLimits::new(20, 1);
    let server = Server::with_provider(FakeProvider::default(), limits);
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let lines = events_of(async {
        for _ in 0..21 {
            let _ = get(&routes, "/signin", &[]).await;
        }
    })
    .await;
    let code = "CYX_SIGN_PROVIDER_UNAVAILABLE";
    let event = "sign_in_refused.discovery_failed";
    assert_eq!(lines, vec![line("WARN", event, code, (None, None)); 20]);
    let outcomes = server.refusals.1.lock().unwrap().clone();
    assert_eq!(outcomes[19..], ["unavailable", "too_many_requests"]);
    // One pending attempt was allowed: none of those that failed was left pending (SGN-3.5).
    assert_eq!(server.stored_attempts(), 0);
}

#[tokio::test]
async fn sgn_12_5_test_case_6_a_scope_that_was_not_given_leaves_a_line_and_the_person_enters() {
    let query = "sign_in_scope_missing.accipiter_query";
    let discover = "sign_in_scope_missing.accipiter_discover";
    for (scope, missing) in [
        (Some("openid accipiter:discover"), vec![query]),
        (Some("openid"), vec![discover, query]),
        (Some("openid accipiter:discover accipiter:query"), vec![]),
        (None, vec![]),
    ] {
        let server = Server::new(ID_TOKEN);
        let answer = token_answer(ID_TOKEN);
        let answer = scope.map_or(answer.clone(), |scope| {
            answer.replacen('{', &format!(r#"{{"scope":"{scope}","#), 1)
        });
        server.provider.answer(TOKEN_ENDPOINT, 200, &answer);
        let (reply, lines) = returned(&server).await;
        assert!(format!("{reply:?}").contains("Set(Session, "), "{reply:?}");
        let expected: Vec<Line> = missing
            .iter()
            .map(|event| {
                let mut fields = line("WARN", event, "", (None, None));
                fields.retain(|(name, _)| name != "code");
                fields
            })
            .collect();
        assert_eq!(lines, expected, "{scope:?}");
    }
}

#[tokio::test]
async fn sgn_12_5_a_sign_in_refused_after_the_token_answer_leaves_only_its_refusal() {
    let server = Server::new(ID_TOKEN_WITHOUT_ROLE);
    let answer = token_answer(ID_TOKEN_WITHOUT_ROLE).replacen('{', r#"{"scope":"openid","#, 1);
    server.provider.answer(TOKEN_ENDPOINT, 200, &answer);
    let (_, lines) = returned(&server).await;
    let event = "sign_in_refused.no_role";
    let expected = line("INFO", event, "CYX_SIGN_NO_ROLE", (None, None));
    assert_eq!(lines, [expected]);
}

#[tokio::test]
async fn sgn_12_2_a_return_whose_keys_cannot_be_read_again_says_so() {
    let other_keys = key_set().replace("key-1", "key-2");
    for (seconds, discovery, keys, event, status) in [
        // The keys were just read: they are not read again (SGN-2.2).
        (0, 200, 500, "signature", None),
        (30, 200, 500, "keys_failed", Some(500)),
        (30, 502, 200, "discovery_failed", Some(502)),
    ] {
        let server = Server::new(ID_TOKEN);
        server.provider.answer(KEYS_ADDRESS, 200, &other_keys);
        let feed = server.feed().await;
        let routes = server.routes(&feed);
        let _ = get(&routes, "/signin", &[]).await;
        server.clock.advance(Duration::from_secs(seconds));
        let document = discovery_document();
        server.provider.answer(DISCOVERY, discovery, &document);
        server.provider.answer(KEYS_ADDRESS, keys, &key_set());
        let cookie = attempt_cookie();
        let lines = events_of(async {
            let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
        })
        .await;
        let level = if status.is_some() { "WARN" } else { "INFO" };
        let event = format!("sign_in_refused.{event}");
        let expected = line(level, &event, "CYX_SIGN_FAILED", (None, status));
        assert_eq!(lines, [expected]);
    }
}

#[tokio::test]
async fn sgn_12_2_a_return_after_a_restart_with_the_provider_down_says_so() {
    let server = Server::new(ID_TOKEN);
    {
        let feed = server.feed().await;
        let _ = get(&server.routes(&feed), "/signin", &[]).await;
    }
    let mut other = Server::new(ID_TOKEN);
    other.store = server.store;
    other.provider.answer(DISCOVERY, 503, "");
    let feed = other.feed().await;
    let routes = other.routes(&feed);
    let cookie = attempt_cookie();
    let lines = events_of(async {
        let _ = get(&routes, &valid_return(), &[("Cookie", &cookie)]).await;
    })
    .await;
    let event = "sign_in_refused.discovery_failed";
    let expected = line("WARN", event, "CYX_SIGN_FAILED", (None, Some(503)));
    assert_eq!(lines, [expected]);
}

#[tokio::test]
async fn sgn_12_1_a_failure_of_the_activity_log_leaves_no_line_of_a_refusal() {
    let server = Server::new(ID_TOKEN);
    let failing = &server.recording.failing;
    failing.store(true, std::sync::atomic::Ordering::SeqCst);
    let (reply, lines) = returned(&server).await;
    let page = failure_page_of("CYX_ACT_UNAVAILABLE").with_cookie(attempt_cleared());
    assert_eq!(reply, page);
    assert_eq!(lines, Vec::<Line>::new());
}
