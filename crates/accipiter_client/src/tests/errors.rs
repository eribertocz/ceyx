//! The errors of Accipiter, which keep their name, and the class Ceyx adds (ERR-3).

use ceyx_contracts::error::ErrorClass::{
    self, Cancelled, Internal, Limit, ModelChanged, NotAllowed, NotFound, NotSignedIn,
    NotYetAvailable, Timeout, TooManyRequests, Unavailable,
};
use ceyx_contracts::error::RetryAfterSeconds;
use ceyx_contracts::generated::ErrorUpstreamClass;

use super::laboratory::Laboratory;
use super::support::{
    ana, ask, assert_unavailable, client, neighbor, of_ceyx, query, session, started,
};
use crate::problem::read_problem;
use crate::{Accipiter, NeighborError, ResultFormat};

/// The codes of ERR-3.5, each with the class it has in Ceyx. `ACC_SES_EXPIRED` and
/// `ACC_JOB_NOT_READY` are not shown as errors: their class is that of their own.
const CODES: [(&str, ErrorClass); 15] = [
    ("ACC_SES_EXPIRED", NotFound),
    ("ACC_SES_PUBLICATION_WITHDRAWN", NotFound),
    ("ACC_SES_MODEL_WITHDRAWN", NotFound),
    ("ACC_SES_PINNED_STATE_GONE", NotFound),
    ("ACC_SES_PUBLICATION_NOT_AVAILABLE", NotFound),
    ("ACC_SES_MODEL_INCOMPATIBLE", ModelChanged),
    ("ACC_JOB_EXPIRED", NotFound),
    ("ACC_JOB_PERMISSIONS_CHANGED", NotAllowed),
    ("ACC_JOB_NOT_READY", Internal),
    ("ACC_LIM_RATE", TooManyRequests),
    ("ACC_LIM_CONCURRENCY", TooManyRequests),
    ("ACC_LIM_QUOTA", TooManyRequests),
    ("ACC_JOB_USER_QUOTA", TooManyRequests),
    ("ACC_REC_RESULT_FORMAT_TOO_LARGE", Limit),
    // Last: after it nothing is sent (SGN-5.7).
    ("ACC_IDN_TOO_MANY_FAILURES", Unavailable),
];

/// Every class of Accipiter, with the class of Ceyx where no code says another (ERR-3.4).
const CLASSES: [(&str, ErrorClass); 15] = [
    ("unauthenticated", NotSignedIn),
    ("forbidden", NotAllowed),
    ("not_found", NotFound),
    ("gone", NotFound),
    ("invalid_query", Internal),
    ("result_limit", Limit),
    ("too_large", Limit),
    ("rate_limited", TooManyRequests),
    ("cancelled", Cancelled),
    ("timeout", Timeout),
    ("unavailable", Unavailable),
    ("conflict", Internal),
    ("not_implemented", NotYetAvailable),
    ("internal", Internal),
    ("invalid_request", Internal),
];

/// The error `code` of the class `class`, with the members `more`.
fn error(code: &str, class: &str, more: &str) -> NeighborError {
    let body = format!(
        r#"{{"contract":"accipiter.error","contract_version":"1.0.0","code":"{code}",
        "class":"{class}","message":"Any.","request_id":"r1"{more}}}"#
    );
    read_problem(body.as_bytes(), None).unwrap()
}

#[tokio::test]
async fn err_3_5_test_case_13_each_code_has_its_own_class_and_keeps_its_name() {
    let (laboratory, client, _) = started();
    let session = session(&client, &ana()).await;
    for (code, class) in CODES {
        laboratory.refuses("query", code, 60).await;
        let error = neighbor(ask(&client, &session).await);
        assert_eq!(error.upstream.code, code);
        assert_eq!(error.class, class, "{code}");
        assert_eq!(error.retry_after.unwrap().get(), 60, "{code}");
        assert!(!error.defective_query, "{code}");
    }
}

#[test]
fn err_3_4_test_case_14_a_code_without_a_rule_takes_the_class_of_its_class() {
    for (class, expected) in CLASSES {
        let error = error("ACC_NEW", class, "");
        assert_eq!(error.class, expected, "{class}");
        assert_eq!(error.upstream.class.as_str(), class);
    }
    // A class of a later version is an unexpected failure.
    let later = error("ACC_NEW", "melted", "");
    assert_eq!(later.class, Internal);
    assert_eq!(later.upstream.class, ErrorUpstreamClass::Internal);
}

#[test]
fn err_3_2_test_case_4_a_query_menura_refuses_is_defective_unless_the_model_changed() {
    let defect = error("EQRY-04", "invalid_query", "");
    assert!(defect.defective_query);
    assert_eq!(defect.class, Internal);
    assert_eq!(defect.upstream.code, "EQRY-04");
    let changed = error("E_NAME_NOT_FOUND", "invalid_query", "");
    assert!(!changed.defective_query);
    assert_eq!(changed.class, ModelChanged);
    assert!(!error("ACC_REC_REQUEST_MALFORMED", "invalid_request", "").defective_query);
}

#[test]
fn err_3_1_err_3_6_test_case_11_the_place_and_the_diagnostics_are_kept_unchanged() {
    let more = r#","location":"/query/limit","diagnostics":[
        {"code":"EQRY-04","message":"One.","location":"/query/limit"},
        {"code":"EQRY-10","message":"Two."}]"#;
    let error = error("EQRY-04", "invalid_query", more);
    assert_eq!(error.upstream.location.as_deref(), Some("/query/limit"));
    assert_eq!(error.upstream.request_id, "r1");
    let diagnostics = error.upstream.diagnostics.unwrap();
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0].message, "One.");
    assert_eq!(diagnostics[0].location.as_deref(), Some("/query/limit"));
    assert_eq!(diagnostics[1].code, "EQRY-10");
    assert_eq!(diagnostics[1].location, None);
}

#[test]
fn con_13_11_the_wait_is_that_of_the_document_or_of_the_header() {
    let body = |more: &str| {
        format!(
            r#"{{"contract":"accipiter.error","contract_version":"1.0.0","code":"ACC_LIM_RATE",
            "class":"rate_limited","message":"Any.","request_id":"r1"{more}}}"#
        )
    };
    let wait = |more: &str, header: Option<&[u8]>| {
        let error = read_problem(body(more).as_bytes(), header).unwrap();
        error.retry_after.map(RetryAfterSeconds::get)
    };
    assert_eq!(wait(r#","retry_after_seconds":12"#, Some(b"9")), Some(12));
    assert_eq!(wait("", Some(b"9")), Some(9));
    assert_eq!(wait("", Some(b"tomorrow")), None);
    assert_eq!(wait("", None), None);
    let no_list = body(r#","diagnostics":{}"#);
    assert_eq!(read_problem(no_list.as_bytes(), None), None);
}

#[tokio::test]
async fn err_6_1_adm_6_2_every_answer_and_every_error_has_the_identifier_of_accipiter() {
    let (laboratory, client, _) = started();
    let person = ana();
    let (ticket, capabilities) = session(&client, &person).await;
    let question = query(super::support::QUESTION, ResultFormat::Arrow);
    let called = client.query(&person, &ticket, &capabilities, &question);
    let crate::QueryAnswer::Arrow(stream) = called.await.outcome.unwrap() else {
        panic!("not in arrow");
    };
    assert_eq!(stream.request_id.0.len(), 36);
    laboratory.refuses("query", "ACC_INTERNAL", 1).await;
    let called = client.query(&person, &ticket, &capabilities, &question);
    let error = neighbor(called.await);
    assert_eq!(error.upstream.request_id.len(), 36);
    assert_ne!(error.upstream.request_id, stream.request_id.0);
}

#[tokio::test]
async fn prf_4_1_an_answer_that_is_not_of_accipiter_is_one_that_never_came() {
    use super::scripted::Scripted;
    let page = "<html>Bad gateway</html>".to_owned();
    let large = "x".repeat(2_000_000);
    let answers = vec![
        (502, "", page.clone()),
        (200, "", page.clone()),
        (302, "location: /other\r\n", String::new()),
        (500, "", large.clone()),
        (200, "", large),
        (503, "", page),
    ];
    let accipiter = Scripted::start(answers).await;
    let (client, clock) = client(&accipiter.address);
    for _ in 0..5 {
        assert_unavailable(&of_ceyx(client.capabilities(&ana()).await));
    }
    let failure = of_ceyx(client.receipt_keys().await);
    assert_eq!(failure.code_text(), "CYX_RCT_KEYS_UNAVAILABLE");
    // None of them stated a wait: none was tried again (ERR-3.7).
    assert!(clock.waits().is_empty());
}

#[tokio::test]
async fn con_13_2_nothing_of_the_call_is_in_a_failure() {
    let laboratory = Laboratory::start(&[]);
    let (client, _) = client(&laboratory.address);
    let case = r#"{"people":{"ana":{"token":"right"}}}"#;
    laboratory.case(case).await;
    let marked = super::support::caller("MARKED");
    let called = client.capabilities(&marked).await;
    let printed = format!("{called:?}");
    assert!(!printed.contains("MARKED"), "{printed}");
    assert_eq!(neighbor(called).class, NotSignedIn);
}

#[tokio::test]
async fn prf_4_1_an_error_longer_than_a_small_document_is_not_read_to_its_end() {
    use super::scripted::Scripted;
    let (_laboratory, other, _) = started();
    let (ticket, capabilities) = session(&other, &ana()).await;
    let accipiter = Scripted::start(vec![(500, "", "x".repeat(4_000_000))]).await;
    let (client, _) = client(&accipiter.address);
    let question = query(super::support::QUESTION, ResultFormat::Arrow);
    let called = client
        .query(&ana(), &ticket, &capabilities, &question)
        .await;
    assert_unavailable(&of_ceyx(called));
}
