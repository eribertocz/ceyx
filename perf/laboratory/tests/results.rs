//! The results of the laboratory and what a case makes wrong of them (PRF-2.12).

#[cfg(test)]
mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use ceyx_perf_fixtures::{Built, Fixture, Question, fingerprint};
use serde_json::{Value, json};

use support::{Laboratory, payload_of, request, rows_of, verified};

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
async fn prf_2_12_a_case_asks_for_a_wrong_signature_once() {
    let laboratory = Laboratory::start(&[]);
    let question = a_table();
    let keys = laboratory.keys().await;
    laboratory.case(&once(&json!("wrong_signature"))).await;
    for is_right in [false, true] {
        let answer = laboratory.query(&question.query, "json").await.json();
        let receipt = verified(answer["receipt"].as_str().unwrap(), &keys);
        assert_eq!(receipt.is_some(), is_right);
    }
}

#[tokio::test]
async fn prf_2_12_a_changed_value_is_another_in_every_question() {
    let laboratory = Laboratory::start(&[]);
    let keys = laboratory.keys().await;
    let limits = json!({"requests_per_minute": 1000});
    let failure = json!({"operation": "query", "fault": "changed_value"});
    laboratory
        .case(&json!({"limits": limits, "failures": [failure]}))
        .await;
    for question in [Fixture::DashboardA, Fixture::DashboardB]
        .iter()
        .flat_map(|fixture| fixture.questions())
    {
        let built = Built::of(&question.columns, &*question.rows).unwrap();
        let right: Value = serde_json::from_str(&built.json_rows.unwrap()).unwrap();
        let answer = laboratory.query(&question.query, "json").await.json();
        assert_ne!(answer["rows"], right, "{}", question.name);
        let receipt = verified(answer["receipt"].as_str().unwrap(), &keys).unwrap();
        assert_eq!(receipt["result"]["fingerprint"], built.fingerprint);
        let answer = laboratory.query(&question.query, "arrow").await;
        assert_eq!(rows_of(&answer.body), Some(built.rows));
        assert_ne!(answer.body, built.arrow, "{}", question.name);
    }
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
        let wait = Duration::from_millis(300);
        assert!(start.elapsed() >= wait, "{fault}");
        // A slow answer starts late; a silent one starts at once and stops in the middle.
        assert_eq!(answer.first >= wait, fault == "slow", "{fault}");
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

#[tokio::test]
async fn prf_2_12_a_query_that_is_cancelled_stops_without_a_receipt() {
    let laboratory = Arc::new(Laboratory::start(&[]));
    let query = a_table().query;
    for fault in ["slow", "silence"] {
        let failure = json!({"operation": "query", "times": 1, "fault": {fault: 20000}});
        let limits = json!({"concurrent_requests": 1});
        laboratory
            .case(&json!({"limits": limits, "failures": [failure]}))
            .await;
        let (asking, query) = (Arc::clone(&laboratory), query.clone());
        let asked = tokio::spawn({
            let query = query.clone();
            async move { asking.query(&query, "arrow").await }
        });
        let id = laboratory.running().await;
        let path = format!("/v1/requests/{id}");
        let ask = async |method: &str, path: &str| {
            let answer = laboratory.ask(method, path, &[], "").await.unwrap();
            (answer.status.as_u16(), answer.json())
        };
        assert_eq!(ask("GET", &path).await.1["status"], "running");
        let (status, cancelled) = ask("DELETE", &path).await;
        assert_eq!((status, &cancelled["status"]), (202, &json!("cancelled")));
        assert_eq!(cancelled["error"]["code"], "ACC_REC_CANCELLED");
        let answer = asked.await.unwrap();
        if fault == "slow" {
            assert_eq!(answer.json()["code"], "ACC_REC_CANCELLED");
        } else {
            assert!(!answer.is_whole);
            assert_eq!(rows_of(&answer.body), None);
        }
        assert_eq!(ask("DELETE", &path).await.0, 200);
        assert_eq!(ask("GET", &format!("/v1/receipts/{id}")).await.0, 404);
        // Its place is free: the limit is one query at once.
        assert_eq!(laboratory.query(&query, "json").await.status, 200);
    }
    let seen = laboratory.seen().await;
    assert_eq!(seen["cancelled"], json!({"query": 2}));
    assert_eq!(seen["running"], json!({}));
}

#[tokio::test]
async fn prf_2_12_the_now_and_the_time_zone_of_a_query_are_checked_and_signed() {
    let laboratory = Laboratory::start(&[]);
    let mut asked: Value = serde_json::from_str(&request(&a_table().query, "json")).unwrap();
    let ask = async |asked: &Value| {
        let body = asked.to_string();
        let answer = laboratory.ask("POST", "/v1/query", &[], &body).await;
        answer.unwrap().json()
    };
    asked["reference_time"] = json!("abc");
    let refused = ask(&asked).await;
    assert_eq!(refused["code"], "ACC_REC_REQUEST_MALFORMED");
    assert_eq!(refused["location"], "/reference_time");
    asked["reference_time"] = json!("2026-11-28T08:00:00Z");
    asked["time_zone"] = json!("Mars/Olympus");
    let refused = ask(&asked).await;
    assert_eq!(refused["code"], "EQRY-02");
    assert_eq!(refused["location"], "/time_zone");
    asked["time_zone"] = json!("Asia/Tokyo");
    let keys = laboratory.keys().await;
    // The second is of the cache; another publication is another result.
    for (manifest, is_cached) in [("m-1", false), ("m-1", true), ("m-2", false)] {
        laboratory.case(&json!({"manifest_id": manifest})).await;
        let answer = ask(&asked).await;
        let receipt = verified(answer["receipt"].as_str().unwrap(), &keys).unwrap();
        assert_eq!(receipt["time_zone"], "Asia/Tokyo");
        assert_eq!(receipt["reference_time"], "2026-11-28T08:00:00Z");
        assert_eq!(receipt["manifest_id"], manifest);
        assert_eq!(receipt["cache"], is_cached, "{manifest}");
    }
}

/// The members of a receipt, in their canonical order.
#[cfg(test)]
const MEMBERS: [&str; 21] = [
    "audit_link",
    "cache",
    "columns",
    "computed_at",
    "confidence",
    "contract",
    "contract_version",
    "data_versions_hash",
    "delivered_at",
    "engine",
    "freshness",
    "manifest_id",
    "model",
    "notices",
    "permissions_notice",
    "receipt_id",
    "reference_time",
    "repeatable_until",
    "result",
    "session_id",
    "time_zone",
];

#[tokio::test]
async fn prf_2_12_a_receipt_is_in_its_canonical_form_whatever_the_case_writes_in_it() {
    let laboratory = Laboratory::start(&[]);
    let keys = laboratory.keys().await;
    let cases = [
        json!({}),
        // Texts that JSON escapes, in what the receipt says of the publication and the model.
        json!({"manifest_id": "m\"\\\n-\u{e9}", "model": "v\u{1}\u{7f}"}),
        json!({"receipt_members": {"added": {"b": 1, "a": [null]}, "confidence": "partial"}}),
    ];
    let mut receipts = Vec::new();
    for case in &cases {
        laboratory.case(case).await;
        // The second answer to the same bytes is of a body already read: another delivery of its own.
        let mut identifiers = Vec::new();
        for _ in 0..2 {
            let document = laboratory.query(&a_table().query, "json").await.json();
            let jws = document["receipt"].as_str().unwrap();
            let receipt = verified(jws, &keys).unwrap();
            assert_eq!(receipt["receipt_id"], document["request_id"]);
            // `Value` writes its members in the canonical order.
            assert_eq!(receipt.to_string().as_bytes(), payload_of(jws));
            identifiers.push(receipt["receipt_id"].clone());
            receipts.push(receipt);
        }
        assert_ne!(identifiers[0], identifiers[1]);
    }
    assert_eq!(receipts[2]["manifest_id"], cases[1]["manifest_id"]);
    assert_eq!(receipts[2]["model"], cases[1]["model"]);
    assert_eq!(receipts[4]["added"], cases[2]["receipt_members"]["added"]);
    assert_eq!(receipts[4]["confidence"], "partial");
    assert_eq!(receipts[0]["confidence"], "verifiable");
    let members =
        |receipt: &Value| -> Vec<String> { receipt.as_object().unwrap().keys().cloned().collect() };
    assert_eq!(members(&receipts[0]), MEMBERS);
}
