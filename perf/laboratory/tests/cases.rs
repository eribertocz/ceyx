//! The receipt keys of the laboratory and what a case may not ask (PRF-2.12).

#[cfg(test)]
mod support;

use std::sync::Arc;
use std::time::Duration;

use ceyx_perf_fixtures::Fixture;
use serde_json::{Value, json};

use support::{Laboratory, ask, verified};

/// The first query of Dashboard A.
#[cfg(test)]
fn a_query() -> Value {
    Fixture::DashboardA.questions().swap_remove(0).query
}

#[tokio::test]
async fn prf_2_12_the_keys_can_be_out_of_reach_and_turned_while_it_runs() {
    let laboratory = Laboratory::start(&[]);
    let failure = json!({"operation": "receiptKeys", "times": 1, "fault": "unreachable"});
    laboratory.case(&json!({"failures": [failure]})).await;
    let path = "/.well-known/accipiter-receipt-keys";
    assert!(ask(laboratory.port, "GET", path, &[], "").await.is_err());
    let before = laboratory.keys().await;
    let old = laboratory.query(&a_query(), "json").await.json();
    laboratory.case(&json!({"receipt_key": 1})).await;
    let new = laboratory.query(&a_query(), "json").await.json();
    assert_eq!(verified(new["receipt"].as_str().unwrap(), &before), None);
    let revoked = json!({"revoked_receipt_keys": {"0": "2026-12-01T00:00:00Z"}});
    laboratory.case(&revoked).await;
    let after = laboratory.keys().await;
    let [newest, oldest] = after["keys"].as_array().unwrap().as_slice() else {
        panic!("two keys are published")
    };
    assert_eq!(oldest["accipiter_revoked_from"], "2026-12-01T00:00:00Z");
    // The key in force stays in force when a case names none.
    let last = laboratory.query(&a_query(), "json").await.json();
    for (answer, key) in [(&old, oldest), (&new, newest), (&last, newest)] {
        assert_eq!(in_its_time(answer, &after), key["kid"]);
    }
    let reason = laboratory.refused(&json!({"receipt_key": 0})).await;
    assert!(reason.contains("was replaced"), "{reason}");
    assert_eq!(laboratory.control("DELETE", "/case", "").await.status, 204);
    assert_eq!(laboratory.keys().await, before);
    let again = laboratory.query(&a_query(), "json").await.json();
    assert_eq!(in_its_time(&again, &before), oldest["kid"]);
}

/// The key that signed the receipt of `answer`, which was in force when it was delivered.
#[cfg(test)]
fn in_its_time(answer: &Value, keys: &Value) -> Value {
    let jws = answer["receipt"].as_str().unwrap();
    let receipt = verified(jws, keys).unwrap();
    let delivered = receipt["delivered_at"].as_str().unwrap();
    let mut entries = keys["keys"].as_array().unwrap().iter();
    let key = entries.find(|key| verified(jws, &json!({"keys": [key]})).is_some());
    let key = key.unwrap();
    // The instants have one form, so their order is that of their texts.
    assert!(key["accipiter_signs_from"].as_str().unwrap() <= delivered);
    let until = key["accipiter_signs_until"].as_str();
    assert!(until.is_none_or(|until| delivered <= until));
    key["kid"].clone()
}

#[tokio::test]
async fn prf_2_12_every_receipt_is_of_a_key_in_force_while_the_keys_turn() {
    let laboratory = Arc::new(Laboratory::start(&[]));
    let limits = json!({"requests_per_minute": 100_000});
    laboratory.case(&json!({"limits": limits})).await;
    let asking: Vec<_> = (0..4)
        .map(|_| {
            let laboratory = Arc::clone(&laboratory);
            tokio::spawn(async move {
                let mut answers = Vec::new();
                for _ in 0..100 {
                    answers.push(laboratory.query(&a_query(), "json").await.json());
                }
                answers
            })
        })
        .collect();
    for key in 1..=20 {
        let case = json!({"limits": limits, "receipt_key": key});
        laboratory.case(&case).await;
        tokio::time::sleep(Duration::from_millis(3)).await;
    }
    let mut answers = Vec::new();
    for asked in asking {
        answers.extend(asked.await.unwrap());
    }
    let keys = laboratory.keys().await;
    let signers: std::collections::BTreeSet<String> = answers
        .iter()
        .map(|answer| in_its_time(answer, &keys).to_string())
        .collect();
    assert!(signers.len() > 1, "the keys turned while it answered");
}

/// Failures that could never happen, each with a part of the reason.
const NO_FAILURES: [(&str, &str); 10] = [
    (
        r#"{"operation":"query","question":"p_none/value","fault":"cut"}"#,
        "no fixture in use has the question p_none/value",
    ),
    (
        r#"{"operation":"getCatalog","question":"p_kpi_01/value","fault":"cut"}"#,
        "asks no question",
    ),
    (
        r#"{"operation":"query","times":0,"fault":"cut"}"#,
        "0 times",
    ),
    (
        r#"{"operation":"receiptKeys","person":"ana","fault":"cut"}"#,
        "nobody in particular",
    ),
    (
        r#"{"operation":"fieldValues","fault":"wrong_signature"}"#,
        "only query",
    ),
    (
        r#"{"operation":"getCatalog","fault":"changed_value"}"#,
        "only query",
    ),
    (r#"{"operation":"healthz","fault":"cut"}"#, "has no middle"),
    (
        r#"{"operation":"query","fault":{"silence":0}}"#,
        "0 milliseconds",
    ),
    (
        r#"{"operation":"query","fault":{"refusal":{"code":"ACC_NEW","class":"internal"}}}"#,
        "say its class and its status",
    ),
    (
        r#"{"operation":"query","fault":{"refusal":{"code":"ACC_NEW","class":"new","status":500}}}"#,
        "no class new",
    ),
];

/// Other members that would do nothing.
const NO_CASES: [&str; 5] = [
    r#"{"members":{"query":{"new":1}}}"#,
    r#"{"people":{"ana":{"hidden":["sales.nothing"]}}}"#,
    r#"{"receipt_key":1000000}"#,
    r#"{"revoked_receipt_keys":{"3":"2026-12-01T00:00:00Z"}}"#,
    r#"{"revoked_receipt_keys":{"0":"yesterday"}}"#,
];

#[tokio::test]
async fn prf_2_12_a_case_that_could_do_nothing_is_refused_with_the_reason() {
    let laboratory = Laboratory::start(&["--fixtures", "dashboard_a"]);
    for (failure, reason) in NO_FAILURES {
        let failure: Value = serde_json::from_str(failure).unwrap();
        let given = laboratory.refused(&json!({"failures": [failure]})).await;
        assert!(given.contains(reason), "{failure}: {given}");
    }
    for case in NO_CASES {
        laboratory
            .refused(&serde_json::from_str(case).unwrap())
            .await;
    }
    // A case that is refused changes nothing.
    assert_eq!(laboratory.query(&a_query(), "json").await.status, 200);
}
