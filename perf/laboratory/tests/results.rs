//! The results of the laboratory and what a case makes wrong of them (PRF-2.12).

#[cfg(test)]
mod support;

use std::time::{Duration, Instant};

use ceyx_perf_fixtures::{Built, Fixture, Question, fingerprint};
use serde_json::{Value, json};

use support::{Laboratory, rows_of, verified};

/// A question of Dashboard B with rows enough to be cut.
#[cfg(test)]
fn a_table() -> Question {
    let mut questions = Fixture::DashboardB.questions();
    let place = questions
        .iter()
        .position(|question| question.name.ends_with("/rows"))
        .unwrap();
    questions.swap_remove(place)
}

/// The case in which `fault` happens to the next query.
#[cfg(test)]
fn once(fault: &Value) -> Value {
    json!({"failures": [{"operation": "query", "times": 1, "fault": fault}]})
}

#[tokio::test]
async fn prf_2_12_every_result_has_a_receipt_that_signs_it_in_both_formats() {
    let laboratory = Laboratory::start(&[]);
    laboratory
        .case(&json!({"limits": {"requests_per_minute": 1000}}))
        .await;
    let keys = laboratory.keys().await;
    for question in [Fixture::DashboardA, Fixture::DashboardB]
        .iter()
        .flat_map(|fixture| fixture.questions())
    {
        let signed = fingerprint(&question.columns, &*question.rows).unwrap();
        let answer = laboratory.query(&question.query, "json").await;
        let document = answer.json();
        let receipt = verified(document["receipt"].as_str().unwrap(), &keys).unwrap();
        assert_eq!(
            receipt["result"]["fingerprint"], signed,
            "{}",
            question.name
        );
        assert_eq!(receipt["result"]["rows"], question.rows.count());
        assert_eq!(receipt["receipt_id"], document["request_id"]);
        let written = Built::of(&question.columns, &*question.rows).unwrap();
        let expected: Value = serde_json::from_str(&written.json_rows.unwrap()).unwrap();
        assert_eq!(document["rows"], expected);

        let answer = laboratory.query(&question.query, "arrow").await;
        assert_eq!(
            answer.headers["content-type"],
            "application/vnd.apache.arrow.stream"
        );
        assert_eq!(rows_of(&answer.body), Some(question.rows.count()));
        let id = answer.headers["accipiter-request-id"].to_str().unwrap();
        let path = format!("/v1/receipts/{id}");
        let receipt = laboratory.ask("GET", &path, &[], "").await.unwrap();
        let text = String::from_utf8(receipt.body).unwrap();
        let receipt = verified(&text, &keys).unwrap();
        assert_eq!(receipt["result"]["fingerprint"], signed);
    }
}

#[tokio::test]
async fn prf_2_12_a_case_asks_for_a_wrong_signature_and_a_changed_value_once() {
    let laboratory = Laboratory::start(&[]);
    let question = a_table();
    let right = laboratory.query(&question.query, "json").await.json();
    let keys = laboratory.keys().await;
    laboratory.case(&once(&json!("wrong_signature"))).await;
    let wrong = laboratory.query(&question.query, "json").await.json();
    assert_eq!(wrong["rows"], right["rows"]);
    assert_eq!(verified(wrong["receipt"].as_str().unwrap(), &keys), None);
    laboratory.case(&once(&json!("changed_value"))).await;
    let changed = laboratory.query(&question.query, "json").await.json();
    assert_ne!(changed["rows"], right["rows"]);
    let receipt = verified(changed["receipt"].as_str().unwrap(), &keys).unwrap();
    let signed = fingerprint(&question.columns, &*question.rows).unwrap();
    assert_eq!(receipt["result"]["fingerprint"], signed);
    let again = laboratory.query(&question.query, "json").await.json();
    assert_eq!(again["rows"], right["rows"]);
    assert!(verified(again["receipt"].as_str().unwrap(), &keys).is_some());
}

#[tokio::test]
async fn prf_2_12_a_cut_stream_has_no_end_and_no_receipt() {
    let laboratory = Laboratory::start(&[]);
    let question = a_table();
    laboratory.case(&once(&json!("cut"))).await;
    let answer = laboratory.query(&question.query, "arrow").await;
    assert_eq!(answer.status, 200);
    assert!(!answer.is_whole && !answer.body.is_empty());
    assert_eq!(rows_of(&answer.body), None);
    let id = answer.headers["accipiter-request-id"].to_str().unwrap();
    let receipt = laboratory
        .ask("GET", &format!("/v1/receipts/{id}"), &[], "")
        .await
        .unwrap();
    assert_eq!(receipt.status, 404);
    assert_eq!(receipt.json()["code"], "ACC_RCP_NOT_FOUND");
    let status = laboratory
        .ask("GET", &format!("/v1/requests/{id}"), &[], "")
        .await
        .unwrap();
    assert_eq!(status.json()["status"], "failed");
}

#[tokio::test]
async fn prf_2_12_an_answer_is_slow_or_silent_as_long_as_the_case_says() {
    let laboratory = Laboratory::start(&[]);
    let question = a_table();
    for fault in ["slow", "silence"] {
        laboratory.case(&once(&json!({fault: 300}))).await;
        let start = Instant::now();
        let answer = laboratory.query(&question.query, "arrow").await;
        assert!(start.elapsed() >= Duration::from_millis(300), "{fault}");
        assert_eq!(
            rows_of(&answer.body),
            Some(question.rows.count()),
            "{fault}"
        );
    }
}

#[tokio::test]
async fn prf_2_12_a_failure_names_its_question_and_its_person() {
    let laboratory = Laboratory::start(&[]);
    let questions = Fixture::DashboardA.questions();
    let refusal = json!({"refusal": {"code": "ACC_EXD_SOURCE_UNAVAILABLE"}});
    let failure = json!({
        "operation": "query",
        "question": questions[1].name,
        "person": "anybody",
        "fault": refusal,
    });
    laboratory.case(&json!({"failures": [failure]})).await;
    for (question, status) in questions.iter().zip([200, 503, 200]) {
        let answer = laboratory.query(&question.query, "json").await;
        assert_eq!(answer.status, status, "{}", question.name);
    }
}

#[tokio::test]
async fn prf_2_12_a_query_outside_the_fixtures_is_an_error_and_never_a_result() {
    let laboratory = Laboratory::start(&[]);
    let answer = laboratory
        .query(&json!({"metrics": ["nothing"]}), "json")
        .await;
    assert_eq!(answer.status, 422);
    assert_eq!(answer.headers["content-type"], "application/problem+json");
    let problem = answer.json();
    assert_eq!(problem["contract"], "accipiter.error");
    assert_eq!(problem["class"], "invalid_query");
    assert_eq!(problem["source"], "menura");
    assert_eq!(
        problem["request_id"],
        answer.headers["accipiter-request-id"].to_str().unwrap()
    );
    for (body, code) in [
        ("[]", "ACC_REC_REQUEST_MALFORMED"),
        (
            r#"{"contract":"accipiter.request","contract_version":"1.0.0"}"#,
            "ACC_REC_QUERY_OR_SQL",
        ),
        (
            r#"{"contract":"accipiter.request","contract_version":"1.0.0","roles":[]}"#,
            "ACC_REC_REQUEST_MALFORMED",
        ),
    ] {
        let answer = laboratory.ask("POST", "/v1/query", &[], body).await;
        assert_eq!(answer.unwrap().json()["code"], code, "{body}");
    }
}

#[tokio::test]
async fn prf_2_12_the_large_fixtures_are_served_as_streams_only() {
    let laboratory = Laboratory::start(&["--fixtures", "reference_pivot"]);
    let question = Fixture::ReferencePivot.questions().swap_remove(0);
    let answer = laboratory.query(&question.query, "arrow").await;
    assert_eq!(rows_of(&answer.body), Some(50_000));
    let answer = laboratory.query(&question.query, "json").await;
    assert_eq!(answer.json()["code"], "ACC_REC_RESULT_FORMAT_TOO_LARGE");
}
