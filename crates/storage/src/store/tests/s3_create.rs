//! The create of the S3 store (STO-4.6, STO-4.12, STO-4.13, PRF-4.12, PRF-5.3) and its proof
//! (STO-4.2).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Randomness, ScriptedRandomness};

use super::code_and_wait;
use super::name;
use super::s3_neighbor::{
    Neighbor, START, Script, keys_with, plain_rig, rig, status, yield_a_few_times,
};
use crate::store::{CreateOutcome, ObjectStore, prove_store};

#[tokio::test]
async fn sto_4_6_sto_4_17_a_create_is_a_signed_put_if_none_match() {
    let mut neighbor = Neighbor::start(vec![status(200)]).await;
    let rig = plain_rig(&neighbor);
    let outcome = rig.store.create(&name("a/b"), vec![1, 2, 3]).await;
    assert_eq!(outcome.unwrap(), CreateOutcome::Created);
    let request = neighbor.next_request().await;
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("PUT", "/ceyx/site/a/b")
    );
    assert_eq!(request.header("if-none-match"), Some("*"));
    assert_eq!(
        request.header("host"),
        Some(format!("127.0.0.1:{}", neighbor.port).as_str())
    );
    assert_eq!(
        request.header("content-type"),
        Some("application/octet-stream")
    );
    assert_eq!(request.header("x-amz-date"), Some("20261210T090000Z"));
    assert_eq!(request.body, [1, 2, 3]);
    let authorization = request.header("authorization").unwrap();
    assert!(authorization.starts_with(
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20261210/us-east-1/s3/aws4_request, \
         SignedHeaders=host;if-none-match;x-amz-content-sha256;x-amz-date, Signature="
    ));
    assert_eq!(
        request.header("x-amz-content-sha256"),
        Some("039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81")
    );
}

/// The outcome of one create answered by `script`, and the number of requests it made.
async fn create_answered(
    script: Script,
) -> (Result<CreateOutcome, (&'static str, Option<u32>)>, usize) {
    let mut neighbor = Neighbor::start(vec![script]).await;
    let rig = plain_rig(&neighbor);
    let outcome = rig.store.create(&name("a"), vec![1]).await;
    yield_a_few_times().await;
    let outcome = outcome.map_err(|failure| code_and_wait(&failure));
    (outcome, neighbor.received().len())
}

#[tokio::test]
async fn sto_4_12_prf_5_3_each_answer_of_a_create_and_no_retry() {
    let unavailable = Err(("CYX_STO_UNAVAILABLE", Some(5)));
    for (script, expected) in [
        (status(200), Ok(CreateOutcome::Created)),
        (status(412), Ok(CreateOutcome::Exists)),
        (status(409), Ok(CreateOutcome::Unclear)),
        (status(503), Ok(CreateOutcome::Unclear)),
        (status(403), unavailable),
        (Script::Close, Ok(CreateOutcome::Unclear)),
    ] {
        assert_eq!(create_answered(script).await, (expected, 1));
    }
}

#[tokio::test]
async fn prf_4_12_a_create_without_answer_at_five_seconds_is_unclear() {
    let mut neighbor = Neighbor::start(vec![Script::Silence]).await;
    let rig = plain_rig(&neighbor);
    let store = Arc::clone(&rig.store);
    let create = tokio::spawn(async move { store.create(&name("a"), vec![1]).await });
    neighbor.next_request().await;
    rig.clock.advance(Duration::from_millis(4_999));
    yield_a_few_times().await;
    assert!(!create.is_finished());
    rig.clock.advance(Duration::from_millis(1));
    assert_eq!(create.await.unwrap().unwrap(), CreateOutcome::Unclear);
}

#[tokio::test]
async fn sto_4_13_a_session_token_is_sent_and_signed() {
    let mut neighbor = Neighbor::start(vec![status(200)]).await;
    let rig = rig(&neighbor, keys_with(Some("TOKEN")), Vec::new(), START);
    rig.store.create(&name("a"), vec![1]).await.unwrap();
    let request = neighbor.next_request().await;
    assert_eq!(request.header("x-amz-security-token"), Some("TOKEN"));
    assert!(request.header("authorization").unwrap().contains(
        "SignedHeaders=host;if-none-match;x-amz-content-sha256;x-amz-date;x-amz-security-token,"
    ));
}

#[tokio::test]
async fn sto_4_2_the_proof_passes_on_an_s3_store() {
    let mut neighbor = Neighbor::start(vec![
        status(200),
        status(412),
        Script::EchoFirstPut,
        status(404),
    ])
    .await;
    let rig = plain_rig(&neighbor);
    let randomness: Arc<dyn Randomness> = Arc::new(ScriptedRandomness::new(vec![7; 10]));
    let clock = rig.clock.clone();
    let proved = prove_store(&*rig.store, &clock, &*randomness).await;
    assert!(proved.is_ok());
    let methods: Vec<String> = neighbor
        .received()
        .into_iter()
        .map(|request| request.method)
        .collect();
    assert_eq!(methods, ["PUT", "PUT", "GET", "GET"]);
}
