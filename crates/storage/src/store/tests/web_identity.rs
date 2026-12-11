//! The source `web_identity` (STO-4.20, STO-4.19, CFG-5.14).

use std::time::Duration;

use super::credentials_rig::{
    IN_ONE_HOUR, credentials_rig, token_folder, token_service_answer, web_identity,
    web_identity_variables,
};
use super::s3_neighbor::{Neighbor, Script, found, status, yield_a_few_times};
use super::{code_and_wait, name};
use crate::store::{ObjectStore, TokenServiceAddress};

/// The answer 200 of the token service with the key identifier `key`, expiring at `expiry`.
fn answered(key: &str, expiry: &str) -> Script {
    found(&token_service_answer(key, expiry))
}

#[tokio::test]
async fn sto_4_20_the_request_sent_to_the_token_service() {
    let (_folder, path) = token_folder(100, "a=b c/d:e\n");
    let mut service = Neighbor::start(vec![answered("AKIDTEMP", IN_ONE_HOUR)]).await;
    let store = Neighbor::start(Vec::new()).await;
    let pairs = vec![
        ("AWS_WEB_IDENTITY_TOKEN_FILE", path.display().to_string()),
        (
            "AWS_ROLE_ARN",
            "arn:aws:iam::123456789012:role/ceyx reader".to_owned(),
        ),
    ];
    let rig = credentials_rig(&store, web_identity(&service, pairs));
    rig.store.obtain_first_credentials().await.unwrap();
    let request = service.next_request().await;
    assert_eq!(request.method, "POST");
    assert_eq!(
        request.header("content-type"),
        Some("application/x-www-form-urlencoded")
    );
    assert_eq!(request.header("authorization"), None);
    assert_eq!(
        String::from_utf8(request.body).unwrap(),
        "Action=AssumeRoleWithWebIdentity&Version=2011-06-15\
         &RoleArn=arn%3Aaws%3Aiam%3A%3A123456789012%3Arole%2Fceyx%20reader\
         &RoleSessionName=ceyx&WebIdentityToken=a%3Db%20c%2Fd%3Ae&DurationSeconds=3600"
    );
}

#[tokio::test]
async fn sto_4_20_the_token_file_is_read_again_at_each_attempt() {
    let (_folder, path) = token_folder(101, "first\r\n");
    let scripts = vec![
        answered("AKIDFIRST", "2026-12-10T09:04:00Z"),
        answered("AKIDSECOND", IN_ONE_HOUR),
    ];
    let mut service = Neighbor::start(scripts).await;
    let store = Neighbor::start(vec![found(&[1])]).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await.unwrap();
    std::fs::write(&path, "second\n").unwrap();
    rig.clock.advance(Duration::from_secs(10));
    rig.store.read(&name("a"), 16).await.unwrap();
    let bodies: Vec<String> = service
        .received()
        .into_iter()
        .map(|request| String::from_utf8(request.body).unwrap())
        .collect();
    assert_eq!(bodies.len(), 2);
    assert!(bodies[0].contains("&WebIdentityToken=first&"));
    assert!(bodies[1].contains("&WebIdentityToken=second&"));
}

#[tokio::test]
async fn sto_4_20_the_session_name_is_ceyx_unless_its_variable_is_set() {
    let (_folder, path) = token_folder(102, "token");
    let mut service = Neighbor::start(vec![
        answered("AKIDTEMP", IN_ONE_HOUR),
        answered("AKIDTEMP", IN_ONE_HOUR),
    ])
    .await;
    let store = Neighbor::start(Vec::new()).await;
    let unset = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    unset.store.obtain_first_credentials().await.unwrap();
    let mut pairs = web_identity_variables(&path);
    pairs.push(("AWS_ROLE_SESSION_NAME", "deploy".to_owned()));
    let set = credentials_rig(&store, web_identity(&service, pairs));
    set.store.obtain_first_credentials().await.unwrap();
    let names: Vec<bool> = service
        .received()
        .iter()
        .map(|request| String::from_utf8_lossy(&request.body).contains("&RoleSessionName=deploy&"))
        .collect();
    assert_eq!(names, [false, true]);
}

/// Whether the start of a store whose token service answers `script` succeeds.
async fn start_with(number: u32, script: Script) -> Result<(), ceyx_contracts::error::Failure> {
    let (_folder, path) = token_folder(number, "token");
    let service = Neighbor::start(vec![script]).await;
    let store = Neighbor::start(Vec::new()).await;
    let rig = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    rig.store.obtain_first_credentials().await
}

#[tokio::test]
async fn sto_4_20_an_answer_with_other_elements_gives_the_set_and_one_without_a_value_fails() {
    assert!(
        start_with(103, answered("AKIDTEMP", IN_ONE_HOUR))
            .await
            .is_ok()
    );
    let without_token = String::from_utf8(token_service_answer("AKIDTEMP", IN_ONE_HOUR))
        .unwrap()
        .replace("<SessionToken>session-AKIDTEMP</SessionToken>", "");
    let failure = start_with(104, found(without_token.as_bytes()))
        .await
        .err()
        .unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
}

#[tokio::test]
async fn sto_4_19_sto_4_20_a_large_answer_and_a_403_are_failed_attempts() {
    let mut large = token_service_answer("AKIDTEMP", IN_ONE_HOUR);
    let filler = 70_000 - large.len() - "<Padding></Padding>".len();
    let padding = format!("<Padding>{}</Padding>", "x".repeat(filler));
    let end = large.len() - "</AssumeRoleWithWebIdentityResponse>".len();
    large.splice(end..end, padding.into_bytes());
    assert_eq!(large.len(), 70_000);
    assert!(start_with(105, found(&large)).await.is_err());
    let forbidden = Script::Answer(
        403,
        Vec::new(),
        token_service_answer("AKIDTEMP", IN_ONE_HOUR),
    );
    let failure = start_with(106, forbidden).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert!(start_with(107, status(200)).await.is_err());
}

#[tokio::test]
async fn sto_4_20_a_missing_role_or_an_empty_token_fails_the_start_without_a_call() {
    let (_folder, path) = token_folder(108, "\n");
    let mut service = Neighbor::start(vec![answered("AKIDTEMP", IN_ONE_HOUR); 2]).await;
    let store = Neighbor::start(Vec::new()).await;
    let pairs = vec![("AWS_WEB_IDENTITY_TOKEN_FILE", path.display().to_string())];
    let without_role = credentials_rig(&store, web_identity(&service, pairs));
    let failure = without_role
        .store
        .obtain_first_credentials()
        .await
        .err()
        .unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    let empty_token = credentials_rig(
        &store,
        web_identity(&service, web_identity_variables(&path)),
    );
    let failure = empty_token
        .store
        .obtain_first_credentials()
        .await
        .err()
        .unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    yield_a_few_times().await;
    assert!(service.received().is_empty());
}

#[test]
fn cfg_5_14_the_token_service_of_a_region_and_an_http_address() {
    let address = TokenServiceAddress::for_region("eu-west-1").unwrap();
    assert_eq!(address.as_str(), "https://sts.eu-west-1.amazonaws.com");
    let failure = TokenServiceAddress::new("http://sts.eu-west-1.amazonaws.com")
        .err()
        .unwrap();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
    assert!(TokenServiceAddress::new("https://sts.example.test/").is_ok());
}
