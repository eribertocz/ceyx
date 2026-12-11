//! The renewal of a temporary set (STO-4.19) and its signature (STO-4.13).

use std::sync::Arc;
use std::time::Duration;

use super::credentials_rig::{
    IN_ONE_HOUR, credentials_rig, signed_key, token_folder, token_service_answer, web_identity,
    web_identity_variables,
};
use super::s3_neighbor::{Neighbor, Script, found, found_times, status};
use super::{code_and_wait, name};
use crate::store::{ObjectStore, ReadOutcome, prove_store};

/// The answer 200 of the token service with the key identifier `key`, expiring at `expiry`.
fn answered(key: &str, expiry: &str) -> Script {
    found(&token_service_answer(key, expiry))
}

/// Reads the object `a` of `rig`'s store.
async fn read(
    rig: &super::s3_neighbor::Rig,
) -> Result<ReadOutcome, ceyx_contracts::error::Failure> {
    rig.store.read(&name("a"), 16).await
}

#[tokio::test]
async fn sto_4_19_the_start_makes_one_attempt_and_the_proof_runs_with_its_set() {
    let (_folder, path) = token_folder(110, "token");
    let mut service = Neighbor::start(vec![answered("AKIDPROOF", IN_ONE_HOUR)]).await;
    let scripts = vec![status(200), status(412), Script::EchoFirstPut, status(404)];
    let mut store = Neighbor::start(scripts).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await.unwrap();
    assert_eq!(service.received().len(), 1);
    let randomness = super::randomness();
    prove_store(&*rig.store, &rig.clock, &*randomness)
        .await
        .unwrap();
    let requests = store.received();
    assert_eq!(requests.len(), 4);
    for request in &requests {
        assert_eq!(signed_key(request), "AKIDPROOF");
        assert_eq!(
            request.header("x-amz-security-token"),
            Some("session-AKIDPROOF")
        );
    }
    assert!(service.received().is_empty());
}

#[tokio::test]
async fn sto_4_13_a_request_signed_with_a_temporary_set_signs_its_token() {
    let (_folder, path) = token_folder(111, "token");
    let service = Neighbor::start(vec![answered("AKIDTEMP", IN_ONE_HOUR)]).await;
    let mut store = Neighbor::start(vec![found(&[1])]).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await.unwrap();
    read(&rig).await.unwrap();
    let request = store.next_request().await;
    assert_eq!(
        request.header("x-amz-security-token"),
        Some("session-AKIDTEMP")
    );
    assert!(
        request
            .header("authorization")
            .unwrap()
            .contains("SignedHeaders=host;x-amz-content-sha256;x-amz-date;x-amz-security-token,")
    );
}

#[tokio::test]
async fn sto_4_19_a_set_is_renewed_when_less_than_five_minutes_remain() {
    let (_folder, path) = token_folder(112, "token");
    let scripts = vec![
        answered("AKIDFIRST", "2026-12-10T09:06:00Z"),
        answered("AKIDSECOND", IN_ONE_HOUR),
    ];
    let mut service = Neighbor::start(scripts).await;
    let mut store = Neighbor::start(found_times(2)).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await.unwrap();
    assert_eq!(service.received().len(), 1);
    read(&rig).await.unwrap();
    assert!(service.received().is_empty());
    rig.clock.advance(Duration::from_mins(2));
    read(&rig).await.unwrap();
    assert_eq!(service.received().len(), 1);
    let keys: Vec<String> = store.received().iter().map(signed_key).collect();
    assert_eq!(keys, ["AKIDFIRST", "AKIDSECOND"]);
}

#[tokio::test]
async fn sto_4_19_a_failing_token_service_is_asked_once_every_ten_seconds_until_the_expiry() {
    let (_folder, path) = token_folder(113, "token");
    let mut service = Neighbor::start(vec![answered("AKIDTEMP", "2026-12-10T09:04:00Z")]).await;
    let mut store = Neighbor::start(found_times(240)).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await.unwrap();
    assert_eq!(service.received().len(), 1);
    let mut attempts = vec![0_u64];
    for second in 0..300_u64 {
        let outcome = read(&rig).await;
        if second < 240 {
            assert!(outcome.is_ok(), "{second}");
        } else {
            let failure = outcome.err().unwrap();
            assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
        }
        attempts.extend(service.received().iter().map(|_| second));
        rig.clock.advance(Duration::from_secs(1));
    }
    let expected: Vec<u64> = std::iter::once(0)
        .chain((1..30).map(|tenth| tenth * 10))
        .collect();
    assert_eq!(attempts, expected);
    assert_eq!(store.received().len(), 240);
}

#[tokio::test]
async fn sto_4_19_ten_requests_at_once_wait_for_one_attempt() {
    let (_folder, path) = token_folder(114, "token");
    let mut service = Neighbor::start(vec![answered("AKIDTEMP", IN_ONE_HOUR)]).await;
    let mut store = Neighbor::start(found_times(10)).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    let reads: Vec<_> = (0..10)
        .map(|_| {
            let store = Arc::clone(&rig.store);
            tokio::spawn(async move { store.read(&name("a"), 16).await })
        })
        .collect();
    for task in reads {
        assert_eq!(task.await.unwrap().unwrap(), ReadOutcome::Found(vec![1]));
    }
    assert_eq!(service.received().len(), 1);
    let keys: Vec<String> = store.received().iter().map(signed_key).collect();
    assert_eq!(keys, vec!["AKIDTEMP"; 10]);
}

#[tokio::test]
async fn sto_4_19_a_failed_attempt_keeps_the_set_and_a_later_success_replaces_it() {
    let (_folder, path) = token_folder(115, "token");
    let scripts = vec![
        answered("AKIDFIRST", "2026-12-10T09:04:00Z"),
        status(500),
        answered("AKIDSECOND", IN_ONE_HOUR),
    ];
    let mut service = Neighbor::start(scripts).await;
    let mut store = Neighbor::start(found_times(3)).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await.unwrap();
    read(&rig).await.unwrap();
    rig.clock.advance(Duration::from_secs(10));
    read(&rig).await.unwrap();
    rig.clock.advance(Duration::from_secs(10));
    read(&rig).await.unwrap();
    assert_eq!(service.received().len(), 3);
    let keys: Vec<String> = store.received().iter().map(signed_key).collect();
    assert_eq!(keys, ["AKIDFIRST", "AKIDFIRST", "AKIDSECOND"]);
}

#[tokio::test]
async fn sto_4_7_static_keys_need_no_attempt_and_sign_as_before() {
    let mut store = Neighbor::start(vec![found(&[1])]).await;
    let rig = super::s3_neighbor::plain_rig(&store);
    rig.store.obtain_first_credentials().await.unwrap();
    read(&rig).await.unwrap();
    let request = store.next_request().await;
    assert_eq!(signed_key(&request), "AKIDEXAMPLE");
    assert_eq!(request.header("x-amz-security-token"), None);
    assert!(store.received().is_empty());
}
